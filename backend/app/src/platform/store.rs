//! The store: one SQLite file in the data folder, one connection, and the
//! unit of work every use case runs in (ADR 0003).

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bank_classifier_core::ports::StoreFailure;
use rusqlite::{Connection, ErrorCode, OpenFlags, Row, Transaction};
use time::{Date, OffsetDateTime};

use super::application::{date_of, instant_of};
use super::files::{make_owner_only, owner_only_options};
use super::logging::{self, Cause, Event, Field};
use super::migrations::{self, Migration, MigrationError};

pub const STORE_FILE_NAME: &str = "bank-classifier.sqlite";

/// The open store. Copies share the one connection.
#[derive(Clone)]
pub struct Store {
    connection: Arc<Mutex<Connection>>,
}

impl Store {
    /// Opens the store of this data folder, creating it when there is none,
    /// and applies the pending migrations. Only for the holder of the lock.
    pub fn open(data_dir: &Path, migrations: &[Migration]) -> Result<Self, MigrationError> {
        let file = data_dir.join(STORE_FILE_NAME);
        let existed = file.exists();
        if !existed {
            // Created here and not by SQLite, which would use the default
            // permissions. The journal takes the permissions of this file.
            owner_only_options()
                .create_new(true)
                .open(&file)
                .map_err(|_| StoreFailure::Unavailable)?;
        }
        // Before SQLite opens it: the journal takes the permissions it finds.
        keep_for_the_owner(&file);
        let mut connection = connect(&file).map_err(failure)?;
        migrations::apply(&mut connection, migrations, existed.then_some(&file))?;
        if let Err(error) = keep_no_free_pages(&connection) {
            // The store is as it was and works; the next start tries again.
            let cause = failure(error).into();
            logging::log(Event::Warning, &[Field::Cause(cause)]);
        }
        Ok(Store {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    /// Runs `work` as one atomic change: kept when it succeeds, undone when it
    /// fails or panics.
    pub fn unit_of_work<T, E: From<StoreFailure>>(
        &self,
        work: impl FnOnce(&UnitOfWork<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut connection = self.lock();
        let unit = UnitOfWork {
            transaction: connection.transaction().map_err(failure)?,
        };
        let result = work(&unit)?;
        unit.transaction.commit().map_err(failure)?;
        Ok(result)
    }

    /// Whether the store answers a trivial query that reads the file.
    pub fn check(&self) -> Result<(), StoreFailure> {
        self.lock()
            .query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))
            .map_err(failure)
    }

    /// A panic inside a unit of work has already undone it, so the connection
    /// is as good as before.
    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// One atomic change of the store. The store adapters of the contexts
/// implement their repositories on it.
pub struct UnitOfWork<'store> {
    transaction: Transaction<'store>,
}

impl UnitOfWork<'_> {
    pub fn connection(&self) -> &Connection {
        &self.transaction
    }
}

/// Takes the store and its copy back from other accounts: a backup put back by
/// hand often comes readable by everyone. The journal of a crash is included.
/// Failing to do it does not stop the start, as with the folder.
fn keep_for_the_owner(store_file: &Path) {
    let mut journal = store_file.as_os_str().to_owned();
    journal.push("-journal");
    let copy = migrations::copy_before_migration_path(store_file);
    let failed = [store_file, Path::new(&journal), &copy]
        .into_iter()
        .filter(|file| make_owner_only(file).is_err())
        .count();
    if failed > 0 {
        logging::log(
            Event::Warning,
            &[Field::Cause(Cause::StoreReadableByOthers)],
        );
    }
}

fn connect(file: &Path) -> rusqlite::Result<Connection> {
    let connection = Connection::open_with_flags(
        file,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    set_foreign_keys(&connection, true)?;
    // What is deleted is overwritten.
    connection.pragma_update_and_check(None, "secure_delete", true, |_| Ok(()))?;
    // No second file holds recent data, neither beside the store nor in the
    // temporary folder of the system.
    connection.pragma_update_and_check(None, "journal_mode", "DELETE", |_| Ok(()))?;
    connection.pragma_update(None, "temp_store", "MEMORY")?;
    // The file is written only by a commit, so work that is undone or cut off
    // before it leaves nothing there. The changes wait in memory.
    connection.pragma_update(None, "cache_spill", "OFF")?;
    Ok(connection)
}

/// Every commit gives the pages it freed back to the file system. A commit
/// that fails or is cut off is undone from the journal, which restores the
/// pages in use and cuts the ones added, but knows nothing of a page that was
/// free: what was written there would stay, in a store that does not show it.
/// A store that is new, or made before this setting, is rewritten once, which
/// also cleans it. Only then: setting it writes to the file.
fn keep_no_free_pages(connection: &Connection) -> rusqlite::Result<()> {
    const FULL: i64 = 1;
    let mode: i64 = connection.pragma_query_value(None, "auto_vacuum", |row| row.get(0))?;
    if mode != FULL {
        connection.execute_batch("PRAGMA auto_vacuum = FULL; VACUUM;")?;
    }
    Ok(())
}

/// Changes the setting and reads it back: SQLite ignores the change, without
/// an error, inside a transaction.
pub fn set_foreign_keys(connection: &Connection, on: bool) -> rusqlite::Result<()> {
    connection.pragma_update(None, "foreign_keys", on)?;
    let is_on: bool = connection.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    if is_on != on {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
}

/// A date in the form of `date_text`.
pub fn stored_date(row: &Row<'_>, column: usize) -> rusqlite::Result<Date> {
    stored(row, column, date_of)
}

/// An instant in the form of `instant_text`.
pub fn stored_instant(row: &Row<'_>, column: usize) -> rusqlite::Result<OffsetDateTime> {
    stored(row, column, instant_of)
}

fn stored<T>(
    row: &Row<'_>,
    column: usize,
    read: impl FnOnce(&str) -> Option<T>,
) -> rusqlite::Result<T> {
    let text = row.get_ref(column)?.as_str()?;
    // Without the text, which is data of the person.
    read(text).ok_or(rusqlite::Error::InvalidQuery)
}

/// Reduces an error of the library to a code: its text may quote a value.
pub fn failure(error: rusqlite::Error) -> StoreFailure {
    match error.sqlite_error_code() {
        Some(ErrorCode::ConstraintViolation) => StoreFailure::ConstraintFailed,
        Some(
            ErrorCode::CannotOpen
            | ErrorCode::NotADatabase
            | ErrorCode::DatabaseCorrupt
            | ErrorCode::DatabaseBusy
            | ErrorCode::DatabaseLocked
            | ErrorCode::DiskFull
            | ErrorCode::FileLockingProtocolFailed
            | ErrorCode::PermissionDenied
            | ErrorCode::ReadOnly
            | ErrorCode::SystemIoFailure,
        ) => StoreFailure::Unavailable,
        _ => StoreFailure::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_TABLE: &[Migration] = &[Migration {
        version: 1,
        sql: "CREATE TABLE things (name TEXT NOT NULL UNIQUE) STRICT;",
    }];

    fn names(store: &Store) -> i64 {
        store
            .unit_of_work(|unit| {
                unit.connection()
                    .query_row("SELECT count(*) FROM things", [], |row| row.get(0))
                    .map_err(failure)
            })
            .unwrap()
    }

    fn insert(unit: &UnitOfWork<'_>) -> Result<(), StoreFailure> {
        unit.connection()
            .execute("INSERT INTO things VALUES ('one')", [])
            .map(|_| ())
            .map_err(failure)
    }

    #[test]
    fn a_unit_of_work_is_kept_whole_or_not_at_all() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();

        let refused = store.unit_of_work(|unit| {
            insert(unit)?;
            insert(unit)
        });
        assert_eq!(refused, Err(StoreFailure::ConstraintFailed));
        assert_eq!(names(&store), 0);

        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.unit_of_work(|unit| -> Result<(), StoreFailure> {
                insert(unit)?;
                panic!("in the middle");
            })
        }));
        assert!(panicked.is_err());
        assert_eq!(names(&store), 0, "undone, and the store still answers");

        store.unit_of_work(insert).unwrap();
        assert_eq!(names(&store), 1);
    }

    // C13 (security, cycle 06): undoing does not clean the pages that were
    // free before, and a process killed on the way leaves what is in the file.
    #[test]
    fn nothing_reaches_the_file_before_the_commit() {
        const MARKED: &str = "WITH RECURSIVE numbers (n) AS
                 (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < 20000)
             INSERT INTO things SELECT printf('MARKER %0300d', n) FROM numbers";
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        let run = |unit: &UnitOfWork<'_>, sql: &str| {
            unit.connection()
                .execute(sql, [])
                .map(|_| ())
                .map_err(failure)
        };
        let is_marked = || {
            let content = std::fs::read(folder.path().join(STORE_FILE_NAME)).unwrap();
            content.windows(6).any(|part| part == b"MARKER")
        };
        store.unit_of_work(|unit| run(unit, MARKED)).unwrap();
        assert!(is_marked());
        store
            .unit_of_work(|unit| run(unit, "DELETE FROM things"))
            .unwrap();
        assert!(!is_marked());

        let undone = store.unit_of_work(|unit| {
            run(unit, MARKED)?;
            assert!(!is_marked(), "in the middle");
            Err::<(), _>(StoreFailure::Failed)
        });
        assert_eq!(undone, Err(StoreFailure::Failed));
        assert!(!is_marked(), "after it was undone");
    }

    // C13: a store of an earlier version, with what an import that failed left
    // in its free pages, is cleaned by the first start and keeps its rows.
    #[test]
    fn a_store_with_free_pages_is_cleaned_once_when_it_is_opened() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(STORE_FILE_NAME);
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        store.unit_of_work(insert).unwrap();
        drop(store);
        let earlier = Connection::open(&file).unwrap();
        earlier
            .execute_batch(
                "PRAGMA auto_vacuum = NONE; VACUUM; PRAGMA secure_delete = OFF;
                 CREATE TABLE lost (text TEXT);
                 WITH RECURSIVE numbers (n) AS
                     (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < 1000)
                 INSERT INTO lost SELECT printf('MARKER %0300d', n) FROM numbers;
                 DROP TABLE lost;",
            )
            .unwrap();
        drop(earlier);
        let content = || std::fs::read(&file).unwrap();
        let is_marked = |content: &[u8]| content.windows(6).any(|part| part == b"MARKER");
        assert!(is_marked(&content()));

        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        assert_eq!(names(&store), 1);
        let cleaned = content();
        assert!(!is_marked(&cleaned));
        drop(store);
        drop(Store::open(folder.path(), ONE_TABLE).unwrap());
        assert!(content() == cleaned, "only once");
    }

    #[test]
    fn every_connection_has_the_settings_of_the_design() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        let connection = store.lock();
        let number = |name: &str| -> i64 {
            connection
                .pragma_query_value(None, name, |row| row.get(0))
                .unwrap()
        };
        assert_eq!(number("foreign_keys"), 1);
        assert_eq!(number("secure_delete"), 1);
        assert_eq!(number("temp_store"), 2);
        assert_eq!(number("cache_spill"), 0);
        assert_eq!(number("auto_vacuum"), 1);
        let journal: String = connection
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(journal, "delete");
    }

    #[test]
    fn errors_become_codes() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        let wrong = store.unit_of_work(|unit| {
            unit.connection()
                .execute("INSERT INTO nowhere VALUES (1)", [])
                .map_err(failure)
        });
        assert_eq!(wrong, Err(StoreFailure::Failed));
        assert_eq!(store.check(), Ok(()));
        std::fs::write(folder.path().join(STORE_FILE_NAME), "x".repeat(8192)).unwrap();
        assert_eq!(store.check(), Err(StoreFailure::Unavailable));
    }
}
