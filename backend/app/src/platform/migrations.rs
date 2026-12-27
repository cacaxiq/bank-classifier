//! The migrations runner: numbered plain-SQL files inside the executable,
//! forward-only, applied at start-up (SP-002, Behavior 2; SP-015, Behavior 1).
//!
//! The rule, in full in architecture section 4.2: the store is either as it
//! was or completely updated.
//!
//! - Everything pending goes in **one** transaction, so a start repeated after
//!   a failure copies the same original again. A migration therefore holds no
//!   `BEGIN`, `COMMIT` or `ROLLBACK`; a test below refuses one that does.
//! - Foreign keys are off meanwhile: with them on, dropping a table to rebuild
//!   it deletes everything under it, without an error. They are checked after
//!   each migration instead. So a `DELETE` in a migration cascades to nothing,
//!   and a table is rebuilt as new table, copy, drop, rename, in this order,
//!   with its indexes, and with the views that read it dropped before and
//!   created again after.
//! - Nothing is written to the file before the commit, as on every connection
//!   (`store::connect`).
//! - Every migration comes with a test on a store that holds movements.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use bank_classifier_core::ports::StoreFailure;
use rusqlite::{Connection, Transaction, TransactionBehavior};

use super::files::{owner_only_options, remove_if_present};
use super::store::{failure, set_foreign_keys};

pub struct Migration {
    pub version: u32,
    pub sql: &'static str,
}

/// Every migration of the product, oldest first. One that has been published
/// is never edited: a change is a new file and a new line here.
pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: include_str!("../../migrations/0001_initial_schema.sql"),
}];

/// Why the store is not ready. In every case it is as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationError {
    /// The store itself failed, outside any migration.
    Store(StoreFailure),
    /// The store is damaged, and was not opened.
    Damaged,
    /// There is a journal, and it cannot be told whether it is of this store.
    /// Neither was changed.
    JournalUncertain,
    /// The store records a migration this program does not know.
    NewerStore,
    /// The copy before the migrations could not be made whole.
    Copy(StoreFailure),
    /// This migration failed, and with it all that were pending.
    Migration { version: u32, failure: StoreFailure },
}

impl From<StoreFailure> for MigrationError {
    fn from(failure: StoreFailure) -> Self {
        MigrationError::Store(failure)
    }
}

/// Applies what is pending, all of it or nothing. `existing` is the store file
/// when it was there before this start: it is copied first when anything is
/// pending. Foreign keys are on when this succeeds.
pub fn apply(
    connection: &mut Connection,
    migrations: &[Migration],
    existing: Option<&Path>,
) -> Result<(), MigrationError> {
    let applied = applied_versions(connection).map_err(failure)?;
    let is_known = |version: &i64| {
        migrations
            .iter()
            .any(|migration| i64::from(migration.version) == *version)
    };
    if !applied.iter().all(is_known) {
        return Err(MigrationError::NewerStore);
    }
    let pending: Vec<_> = migrations
        .iter()
        .filter(|migration| !applied.contains(&i64::from(migration.version)))
        .collect();
    if let Some(store_file) = existing {
        // Left by a process killed while copying. What cannot be removed here
        // refuses the update, if there is one to make.
        let _ = remove_partial_copy(store_file);
    }
    if pending.is_empty() {
        return Ok(());
    }
    if let Some(store_file) = existing {
        // Reading the versions has rolled back what a crash left half done,
        // and nothing is being written, so the file is whole.
        copy_before_migration(store_file)
            .map_err(|_| MigrationError::Copy(StoreFailure::Unavailable))?;
    }

    // SQLite ignores this setting inside a transaction.
    set_foreign_keys(connection, false).map_err(failure)?;
    let updated = apply_all(connection, &pending);
    let restored = set_foreign_keys(connection, true);
    updated?;
    Ok(restored.map_err(failure)?)
}

/// Numbers as the store has them: one that fits no migration is unknown, not
/// an error.
fn applied_versions(connection: &Connection) -> rusqlite::Result<Vec<i64>> {
    if !connection.table_exists(None, "applied_migrations")? {
        return Ok(Vec::new());
    }
    connection
        .prepare("SELECT version FROM applied_migrations")?
        .query_map([], |row| row.get(0))?
        .collect()
}

/// An error on the way drops the transaction, which undoes everything.
fn apply_all(connection: &mut Connection, pending: &[&Migration]) -> Result<(), MigrationError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(failure)?;
    transaction
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS applied_migrations (
                version    INTEGER NOT NULL PRIMARY KEY,
                applied_at TEXT    NOT NULL
            ) STRICT;",
        )
        .map_err(failure)?;
    for migration in pending {
        apply_one(&transaction, migration).map_err(|failure| MigrationError::Migration {
            version: migration.version,
            failure,
        })?;
    }
    Ok(transaction.commit().map_err(failure)?)
}

fn apply_one(transaction: &Transaction<'_>, migration: &Migration) -> Result<(), StoreFailure> {
    transaction.execute_batch(migration.sql).map_err(failure)?;
    let is_consistent: bool = transaction
        .query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM pragma_foreign_key_check)",
            [],
            |row| row.get(0),
        )
        .map_err(failure)?;
    if !is_consistent {
        return Err(StoreFailure::ConstraintFailed);
    }
    transaction
        .execute(
            "INSERT INTO applied_migrations (version, applied_at)
             VALUES (?1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
            [migration.version],
        )
        .map(|_| ())
        .map_err(failure)
}

/// Where the copy of this store goes: one generation, beside it. A file with
/// this name is always whole.
pub fn copy_before_migration_path(store_file: &Path) -> PathBuf {
    beside(store_file, ".before-migration")
}

/// Where the copy is written until it is whole. Also where a new store is made
/// and where one with a journal is tried, before a copy is needed.
pub fn partial_copy_path(store_file: &Path) -> PathBuf {
    beside(store_file, ".before-migration.partial")
}

/// With the journal it had, when it was a store being tried.
pub fn remove_partial_copy(store_file: &Path) -> io::Result<()> {
    remove_if_present(&beside(store_file, ".before-migration.partial-journal"))?;
    remove_if_present(&partial_copy_path(store_file))
}

/// Removes the copy, and first the one a killed process left half made: when
/// the whole one cannot be removed, it stays.
pub fn remove_copy_before_migration(store_file: &Path) -> io::Result<()> {
    remove_partial_copy(store_file)?;
    remove_if_present(&copy_before_migration_path(store_file))
}

fn beside(store_file: &Path, suffix: &str) -> PathBuf {
    let mut name = store_file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// For the owner only. The copy of an earlier update stays until this one is
/// whole and takes its name.
fn copy_before_migration(store_file: &Path) -> io::Result<()> {
    let partial = partial_copy_path(store_file);
    remove_partial_copy(store_file)?;
    let copied = write_copy(store_file, &partial)
        .and_then(|()| fs::rename(&partial, copy_before_migration_path(store_file)));
    if copied.is_err() {
        // The refusal is reported either way.
        let _ = remove_partial_copy(store_file);
    }
    copied
}

pub fn write_copy(store_file: &Path, copy: &Path) -> io::Result<()> {
    let mut target = owner_only_options().create_new(true).open(copy)?;
    io::copy(&mut File::open(store_file)?, &mut target)?;
    // On the disk before the migration touches the store.
    target.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::store::{is_same_data, Store, STORE_FILE_NAME};
    use rusqlite::types::Value;
    use std::collections::BTreeMap;
    use tempfile::TempDir;

    const SCHEMA: &str = MIGRATIONS[0].sql;
    const FIRST: Migration = Migration {
        version: 1,
        sql: SCHEMA,
    };
    const GOOD: Migration = Migration {
        version: 2,
        sql: "CREATE TABLE notes (text TEXT NOT NULL) STRICT;
              UPDATE transactions SET description = description || ' (2)';",
    };
    const BROKEN: Migration = Migration {
        version: 3,
        sql: "UPDATE transactions SET amount_cents = 0;
              DELETE FROM category_assignments;
              CREATE TABLE notes (text TEXT);",
    };
    const CORRECTED: Migration = Migration {
        version: 3,
        sql: "INSERT INTO notes VALUES ('corrected');",
    };
    const ORPHANS: Migration = Migration {
        version: 2,
        sql: "DELETE FROM accounts WHERE id = 'account-0';",
    };

    /// Movements enough for the changes not to fit the memory SQLite gives a
    /// connection, so that a failure finds some of them on the disk.
    const MANY: i64 = 12_000;

    /// A data folder whose store, at version 1, holds two accounts with an
    /// import each, `movements` transactions, their assignments and a rule.
    struct Folder {
        folder: TempDir,
    }

    impl Folder {
        fn with(movements: i64) -> Self {
            let folder = Folder {
                folder: tempfile::tempdir().unwrap(),
            };
            drop(Store::open(folder.folder.path(), &[FIRST]).unwrap());
            let mut connection = folder.connect();
            let work = connection.transaction().unwrap();
            work.execute_batch(
                "INSERT INTO categories VALUES
                     ('c', 'o', 'Compras', 'compras', 'spending', 0, 0),
                     ('u', 'o', 'Por categorizar', 'por categorizar', 'uncategorized', 0, 1);
                 INSERT INTO rules VALUES
                     ('r', 'o', 'LOJA', 'loja', 'both', 'c', 'own', 1, 'now');",
            )
            .unwrap();
            for account in ["0", "1"] {
                work.execute(
                    "INSERT INTO accounts VALUES
                         ('account-' || ?1, 'o', 'Conta ' || ?1, 'conta ' || ?1, 'checking', 'now')",
                    [account],
                )
                .unwrap();
                work.execute(
                    "INSERT INTO imports VALUES
                         ('import-' || ?1, 'o', 'account-' || ?1, 'synthetic.csv', 'now', 1, 0, 0)",
                    [account],
                )
                .unwrap();
            }
            work.execute(
                "INSERT INTO column_mappings VALUES
                     ('account-0', 1, 'Data', 'Texto', 'signed', 'Valor', NULL, NULL, 0, 'now')",
                [],
            )
            .unwrap();
            work.execute(
                "WITH RECURSIVE numbers (n) AS
                     (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < ?1)
                 INSERT INTO transactions
                 SELECT 'movement-' || n, 'o', 'account-' || (n % 2), 'import-' || (n % 2), n,
                     '2026-03-01', printf('LOJA INVENTADA %0100d', n), 'loja', 7 * n - 1000
                 FROM numbers",
                [movements],
            )
            .unwrap();
            work.execute_batch(
                "INSERT INTO category_assignments
                 SELECT id, 'c', 'rule', 'r' FROM transactions WHERE row_number % 3 > 0;
                 INSERT INTO category_assignments
                 SELECT id, 'u', 'default', NULL FROM transactions WHERE row_number % 3 = 0;",
            )
            .unwrap();
            work.commit().unwrap();
            folder
        }

        fn store_file(&self) -> PathBuf {
            self.folder.path().join(STORE_FILE_NAME)
        }

        fn copy(&self) -> PathBuf {
            copy_before_migration_path(&self.store_file())
        }

        fn partial_copy(&self) -> PathBuf {
            partial_copy_path(&self.store_file())
        }

        fn bytes(&self) -> Vec<u8> {
            fs::read(self.store_file()).unwrap()
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(self.folder.path())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }

        /// As the product does it.
        fn start(&self, migrations: &[Migration]) -> Result<(), MigrationError> {
            Store::open(self.folder.path(), migrations).map(drop)
        }

        /// As another program would, with foreign keys on.
        fn connect(&self) -> Connection {
            let connection = Connection::open(self.store_file()).unwrap();
            set_foreign_keys(&connection, true).unwrap();
            connection
        }

        /// Every row of every table, whatever the order they are kept in.
        fn rows(&self) -> BTreeMap<String, Vec<String>> {
            let connection = self.connect();
            let mut names = connection
                .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
                .unwrap();
            let names: Vec<String> = names
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            let rows_of = |name: &str| {
                let mut all = connection
                    .prepare(&format!("SELECT * FROM {name}"))
                    .unwrap();
                let columns = all.column_count();
                let mut rows: Vec<String> = all
                    .query_map([], |row| {
                        let values: Result<Vec<Value>, _> =
                            (0..columns).map(|column| row.get(column)).collect();
                        Ok(format!("{:?}", values?))
                    })
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap();
                rows.sort();
                rows
            };
            names
                .into_iter()
                .map(|name| (name.clone(), rows_of(&name)))
                .collect()
        }

        fn number(&self, sql: &str) -> i64 {
            self.connect().query_row(sql, [], |row| row.get(0)).unwrap()
        }

        fn sum_of_amounts(&self) -> i64 {
            self.number("SELECT sum(amount_cents) FROM transactions")
        }
    }

    /// The statement of migration 1 that creates `name`.
    fn statement(name: &str) -> &'static str {
        let start = SCHEMA.find(&format!("CREATE {name} ")).unwrap();
        let length = SCHEMA[start..].find(';').unwrap();
        &SCHEMA[start..=start + length]
    }

    /// `accounts` and `imports` made again, each with one more column.
    fn rebuild_accounts_and_imports() -> Migration {
        let new_table = |name: &str| {
            statement(&format!("TABLE {name}"))
                .replace(&format!("TABLE {name} ("), &format!("TABLE {name}_new ("))
                .replace("owner_id ", "note TEXT, owner_id ")
        };
        let view = statement("VIEW categorized_transactions");
        let sql = format!(
            "DROP VIEW categorized_transactions;
             {accounts}
             INSERT INTO accounts_new (id, owner_id, name, normalized_name, type, created_at)
             SELECT id, owner_id, name, normalized_name, type, created_at FROM accounts;
             DROP TABLE accounts;
             ALTER TABLE accounts_new RENAME TO accounts;
             {imports}
             INSERT INTO imports_new (id, owner_id, account_id, file_name, imported_at,
                 added_count, skipped_count, rejected_count)
             SELECT id, owner_id, account_id, file_name, imported_at,
                 added_count, skipped_count, rejected_count FROM imports;
             DROP TABLE imports;
             ALTER TABLE imports_new RENAME TO imports;
             CREATE INDEX imports_by_account ON imports (account_id);
             {view}",
            accounts = new_table("accounts"),
            imports = new_table("imports"),
        );
        Migration {
            version: 2,
            sql: Box::leak(sql.into_boxed_str()),
        }
    }

    #[test]
    fn versions_are_numbered_from_one_without_gaps() {
        let versions: Vec<_> = MIGRATIONS.iter().map(|one| one.version).collect();
        let expected: Vec<_> = (1..=MIGRATIONS.len() as u32).collect();
        assert_eq!(versions, expected);
    }

    // A `COMMIT` inside a migration would keep what came before it.
    #[test]
    fn no_migration_of_the_product_leaves_the_one_transaction() {
        let folder = tempfile::tempdir().unwrap();
        let store_file = folder.path().join(STORE_FILE_NAME);
        // Empty, and a store: a file of no bytes is one that lost its content.
        drop(Store::open(folder.path(), &[]).unwrap());
        let empty = fs::read(&store_file).unwrap();
        let last = MIGRATIONS.len() as u32 + 1;
        let mut migrations: Vec<_> = MIGRATIONS
            .iter()
            .map(|one| Migration {
                version: one.version,
                sql: one.sql,
            })
            .collect();
        migrations.push(Migration {
            version: last,
            sql: "INSERT INTO nowhere VALUES (1);",
        });
        let refused = Store::open(folder.path(), &migrations).err();
        let failed = MigrationError::Migration {
            version: last,
            failure: StoreFailure::Failed,
        };
        assert_eq!(refused, Some(failed));
        assert!(fs::read(&store_file).unwrap() == empty);
    }

    // SP-002/TC-2
    #[test]
    fn sp002_tc2_a_failing_migration_leaves_the_store_and_says_its_number() {
        let folder = tempfile::tempdir().unwrap();
        let store_file = folder.path().join(STORE_FILE_NAME);
        let copy = copy_before_migration_path(&store_file);
        drop(Store::open(folder.path(), &[FIRST]).unwrap());
        assert!(!copy.exists(), "a new store has nothing to copy");
        drop(Store::open(folder.path(), &[FIRST]).unwrap());
        assert!(!copy.exists(), "nothing pending, nothing copied");
        let before = fs::read(&store_file).unwrap();

        fs::write(&copy, "an older copy").unwrap();
        let refused = Store::open(folder.path(), &[FIRST, GOOD, BROKEN]).err();
        let failed = MigrationError::Migration {
            version: 3,
            failure: StoreFailure::Failed,
        };
        assert_eq!(refused, Some(failed));
        assert_eq!(fs::read(&store_file).unwrap(), before);
        assert_eq!(fs::read(&copy).unwrap(), before);
    }

    // SP-015/TC-1
    #[test]
    fn sp015_tc1_rebuilding_accounts_and_imports_keeps_everything_under_them() {
        let folder = Folder::with(MANY);
        let mut before = folder.rows();
        let sum = folder.sum_of_amounts();
        assert_eq!(before["transactions"].len() as i64, MANY);
        assert_eq!(before["category_assignments"].len() as i64, MANY);

        let store = Store::open(
            folder.folder.path(),
            &[FIRST, rebuild_accounts_and_imports()],
        )
        .unwrap();
        let foreign_keys = store.unit_of_work(|unit| {
            unit.connection()
                .pragma_query_value(None, "foreign_keys", |row| row.get::<_, i64>(0))
                .map_err(failure)
        });
        assert_eq!(foreign_keys, Ok(1), "on for the product");

        let mut after = folder.rows();
        let counts = |rows: &BTreeMap<String, Vec<String>>| -> Vec<(String, usize)> {
            let count = |(name, rows): (&String, &Vec<String>)| (name.clone(), rows.len());
            rows.iter().map(count).collect()
        };
        assert_eq!(before.remove("applied_migrations").unwrap().len(), 1);
        assert_eq!(after.remove("applied_migrations").unwrap().len(), 2);
        assert_eq!(counts(&after), counts(&before));
        assert_eq!(folder.sum_of_amounts(), sum);
        // The two rebuilt have a new column; the others are the same to the
        // last value.
        for name in ["accounts", "imports"] {
            before.remove(name);
            after.remove(name);
        }
        assert!(after == before, "a row changed");
        assert_eq!(
            folder.number("SELECT count(*) FROM categorized_transactions"),
            MANY
        );

        store
            .unit_of_work(|unit| {
                unit.connection()
                    .execute("DELETE FROM accounts WHERE id = 'account-0'", [])
                    .map_err(failure)
            })
            .unwrap();
        let half = MANY / 2;
        for (table, left) in [
            ("transactions", half),
            ("category_assignments", half),
            ("imports", 1),
            ("column_mappings", 0),
        ] {
            let count = folder.number(&format!("SELECT count(*) FROM {table}"));
            assert_eq!(count, left, "{table}");
        }
    }

    // SP-015/TC-2
    #[test]
    fn sp015_tc2_a_migration_that_leaves_orphans_is_refused() {
        let folder = Folder::with(MANY);
        let before = folder.bytes();
        let failed = MigrationError::Migration {
            version: 2,
            failure: StoreFailure::ConstraintFailed,
        };
        assert_eq!(folder.start(&[FIRST, ORPHANS]), Err(failed));
        assert!(folder.bytes() == before, "the store changed");
    }

    // SP-015/TC-3
    #[test]
    fn sp015_tc3_a_start_repeated_after_a_failure_never_loses_the_original() {
        let folder = Folder::with(MANY);
        let (original, rows) = (folder.bytes(), folder.rows());
        for start in 1..=2 {
            let failed = MigrationError::Migration {
                version: 3,
                failure: StoreFailure::Failed,
            };
            assert_eq!(folder.start(&[FIRST, GOOD, BROKEN]), Err(failed));
            assert!(folder.bytes() == original, "store, start {start}");
            let copy = fs::read(folder.copy()).unwrap();
            assert!(copy == original, "copy, start {start}");
            assert_eq!(
                folder.names(),
                [
                    "bank-classifier.sqlite",
                    "bank-classifier.sqlite.before-migration"
                ]
            );
        }
        assert!(folder.rows() == rows);

        // The earlier version still opens it, and the corrected one updates it.
        assert_eq!(folder.start(&[FIRST]), Ok(()));
        assert_eq!(folder.start(&[FIRST, GOOD, CORRECTED]), Ok(()));
        assert_eq!(
            folder.number("SELECT max(version) FROM applied_migrations"),
            3
        );
        assert_eq!(
            folder.number("SELECT count(*) FROM notes WHERE text = 'corrected'"),
            1
        );
        assert_eq!(
            folder.number("SELECT count(*) FROM transactions WHERE description LIKE '% (2)'"),
            MANY
        );
        assert!(is_same_data(&fs::read(folder.copy()).unwrap(), &original));
    }

    // SP-015/TC-3: pages freed by a deletion are not in the journal, so undoing
    // a change that reached the disk would leave copies of the data in them.
    #[test]
    fn sp015_tc3_a_failure_leaves_no_trace_in_the_free_pages() {
        let folder = Folder::with(MANY);
        Store::open(folder.folder.path(), &[FIRST])
            .unwrap()
            .unit_of_work(|unit| {
                unit.connection()
                    .execute("DELETE FROM accounts WHERE id = 'account-1'", [])
                    .map_err(failure)
            })
            .unwrap();
        let before = folder.bytes();
        assert!(folder.start(&[FIRST, GOOD, BROKEN]).is_err());
        assert!(folder.bytes() == before, "the store changed");
    }

    // SP-015/TC-4
    #[test]
    fn sp015_tc4_a_store_of_a_newer_program_is_refused_untouched() {
        for newer in ["2", "0", "-1", "9000000000"] {
            let folder = Folder::with(10);
            folder
                .connect()
                .execute(
                    &format!("INSERT INTO applied_migrations VALUES ({newer}, 'now')"),
                    [],
                )
                .unwrap();
            fs::write(folder.copy(), "an earlier copy").unwrap();
            let before = folder.bytes();
            // With something pending or not.
            for migrations in [&[FIRST][..], &[FIRST, CORRECTED]] {
                assert_eq!(folder.start(migrations), Err(MigrationError::NewerStore));
                assert!(folder.bytes() == before);
                assert_eq!(fs::read(folder.copy()).unwrap(), b"an earlier copy");
            }
        }
    }

    // SP-015/TC-5; a copy cut short is a business test.
    #[test]
    fn sp015_tc5_without_a_copy_there_is_no_migration() {
        let folder = Folder::with(10);
        let before = folder.bytes();
        // A folder in its place, which nothing here removes.
        fs::create_dir(folder.copy()).unwrap();
        assert_eq!(
            folder.start(&[FIRST, GOOD]),
            Err(MigrationError::Copy(StoreFailure::Unavailable))
        );
        assert!(folder.bytes() == before);

        fs::remove_dir(folder.copy()).unwrap();
        assert_eq!(folder.start(&[FIRST, GOOD]), Ok(()));
    }

    // SP-015/TC-5; the copy cut short is a business test.
    #[test]
    fn sp015_tc5_the_earlier_copy_stays_until_the_new_one_is_whole() {
        let folder = Folder::with(10);
        fs::write(folder.copy(), "an earlier copy").unwrap();
        let before = folder.bytes();
        // A folder in the place of the new copy, which nothing here removes.
        fs::create_dir(folder.partial_copy()).unwrap();
        assert_eq!(
            folder.start(&[FIRST, GOOD]),
            Err(MigrationError::Copy(StoreFailure::Unavailable))
        );
        assert!(folder.bytes() == before);
        assert_eq!(fs::read(folder.copy()).unwrap(), b"an earlier copy");
        // It is in the way of the copy only.
        assert_eq!(folder.start(&[FIRST]), Ok(()));

        fs::remove_dir(folder.partial_copy()).unwrap();
        assert_eq!(folder.start(&[FIRST, GOOD]), Ok(()));
        assert!(is_same_data(&fs::read(folder.copy()).unwrap(), &before));
    }

    #[test]
    fn sp015_tc5_what_a_killed_copy_left_is_removed_at_the_next_start() {
        // With something to update and without.
        for migrations in [&[FIRST][..], &[FIRST, GOOD]] {
            let folder = Folder::with(10);
            fs::write(folder.partial_copy(), "half a co").unwrap();
            assert_eq!(folder.start(migrations), Ok(()));
            assert!(!folder.partial_copy().exists());
            assert_eq!(folder.copy().exists(), migrations.len() == 2);
        }
    }

    #[test]
    fn foreign_keys_that_do_not_change_are_an_error() {
        let mut connection = Connection::open_in_memory().unwrap();
        set_foreign_keys(&connection, true).unwrap();
        let inside = connection.transaction().unwrap();
        assert!(set_foreign_keys(&inside, false).is_err());
        assert!(set_foreign_keys(&inside, true).is_ok());
    }
}
