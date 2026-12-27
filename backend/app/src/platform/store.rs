//! The store: one SQLite file in the data folder, one connection, and the
//! unit of work every use case runs in (ADR 0003).

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bank_classifier_core::ports::StoreFailure;
use rusqlite::{Connection, ErrorCode, OpenFlags, Row, Transaction, TransactionBehavior};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::application::{date_of, instant_of};
use super::files::{make_owner_only, owner_only_options, remove_if_present};
use super::journal::{self, Verdict};
use super::logging::{self, Cause, Event, Field};
use super::migrations::{self, Migration, MigrationError};

pub const STORE_FILE_NAME: &str = "bank-classifier.sqlite";

/// The open store. Copies share the one connection.
#[derive(Clone)]
pub struct Store {
    connection: Arc<Mutex<Connection>>,
    file: Arc<Path>,
}

impl Store {
    /// Opens the store of this data folder, creating it when there is none,
    /// and applies the pending migrations. Only for the holder of the lock.
    pub fn open(data_dir: &Path, migrations: &[Migration]) -> Result<Self, MigrationError> {
        let name = data_dir.join(STORE_FILE_NAME);
        let linked = real_file_of(&name);
        let is_link = linked.is_some();
        // From here on there is only the real file: its journal and its copy
        // are beside it.
        let file = linked.unwrap_or(name);
        let existed = file.exists();
        if !existed {
            // Of a store that was taken away. It goes before there is a new
            // one: SQLite would undo it there, with movements of the other.
            remove_if_present(&journal_of(&file)).map_err(|_| StoreFailure::Unavailable)?;
            create(&file)?;
        }
        // Before SQLite opens it: the journal takes the permissions it finds.
        keep_for_the_owner(&file, is_link);
        if existed {
            settle_the_journal(&file)?;
        }
        let mut connection = open_file(&file).map_err(failure)?;
        // Before anything is done with it: the settings of the connection can
        // write in a file, and the copy replaces an earlier one that is good.
        check_whole(&connection, &file)?;
        configure(&connection).map_err(failure)?;
        let cut = cut_at_the_end(&mut connection, &file, |file, end| {
            file.set_len(end)?;
            file.sync_all()
        });
        if let Err(failure) = cut {
            // The store is as it was and works; the next start tries again.
            logging::log(Event::Warning, &[Field::Cause(failure.into())]);
        }
        migrations::apply(&mut connection, migrations, existed.then_some(&file))?;
        if let Err(error) = rewrite_when_needed(&connection) {
            // The store is as it was and works; the next start tries again.
            let cause = failure(error).into();
            logging::log(Event::Warning, &[Field::Cause(cause)]);
        }
        begin_a_run(&connection).map_err(failure)?;
        Ok(Store {
            connection: Arc::new(Mutex::new(connection)),
            file: file.into(),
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
            store_file: &self.file,
        };
        let result = work(&unit)?;
        unit.transaction.commit().map_err(failure)?;
        Ok(result)
    }

    /// Rewrites the store after a unit of work that asked for it.
    pub fn rewrite(&self) -> Result<(), StoreFailure> {
        rewrite_when_needed(&self.lock()).map_err(failure)
    }

    /// The data folder.
    pub fn folder(&self) -> &Path {
        self.file.parent().unwrap_or(&self.file)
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
    store_file: &'store Path,
}

impl UnitOfWork<'_> {
    pub fn connection(&self) -> &Connection {
        &self.transaction
    }

    /// Every deletion of a person's data calls this first, and stops when it
    /// fails: the copy made before an update still has what is to be deleted.
    /// It is not brought back when this unit of work is undone (SP-018,
    /// Behavior 5).
    pub fn remove_copy_before_migration(&self) -> Result<(), StoreFailure> {
        migrations::remove_copy_before_migration(self.store_file)
            .map_err(|_| StoreFailure::Unavailable)
    }

    /// Asks for `Store::rewrite` once this unit of work is kept. The store
    /// remembers it, so a process killed before that does it when it starts.
    pub fn ask_to_rewrite(&self) -> Result<(), StoreFailure> {
        self.transaction
            .pragma_update(None, "user_version", TO_BE_REWRITTEN)
            .map_err(failure)
    }
}

/// The file that the store leads to, when it is a link to one that exists: SQLite
/// keeps the journal beside that one, and somebody who puts a backup back
/// replaces that one (C26). Nothing for an ordinary file, whose path stays as it
/// is, and for a link that leads nowhere.
fn real_file_of(store_file: &Path) -> Option<PathBuf> {
    let is_link = fs::symlink_metadata(store_file).is_ok_and(|file| file.is_symlink());
    let real = is_link.then(|| fs::canonicalize(store_file).ok())?;
    real.map(
        |real| match real.to_str().and_then(without_verbatim_prefix) {
            Some(usual) => PathBuf::from(usual),
            None => real,
        },
    )
}

/// `C:\Dados` of the `\\?\C:\Dados` that Windows gives for a file found through a
/// link: the form that everything else here has, and a person can read.
fn without_verbatim_prefix(path: &str) -> Option<&str> {
    let usual = path.strip_prefix(r"\\?\")?;
    (usual.as_bytes().get(1) == Some(&b':')).then_some(usual)
}

/// Takes the store and its copy back from other accounts: a backup put back by
/// hand often comes readable by everyone. The journal of a crash is included.
/// Failing to do it does not stop the start, as with the folder. A store that a
/// link leads to is not a file of the product, and keeps its own (C25).
fn keep_for_the_owner(store_file: &Path, is_link: bool) {
    let journal = journal_of(store_file);
    let copy = migrations::copy_before_migration_path(store_file);
    let own_store = (!is_link).then_some(store_file);
    let failed = own_store
        .into_iter()
        .chain([journal.as_path(), &copy])
        .filter(|file| make_owner_only(file).is_err())
        .count();
    if failed > 0 {
        logging::log(
            Event::Warning,
            &[Field::Cause(Cause::StoreReadableByOthers)],
        );
    }
}

/// Makes a new, empty store. It takes its name only when it has its first
/// page, so a store of no bytes is always one that lost them.
fn create(file: &Path) -> Result<(), StoreFailure> {
    let unavailable = |_: io::Error| StoreFailure::Unavailable;
    let new = migrations::partial_copy_path(file);
    migrations::remove_partial_copy(file).map_err(unavailable)?;
    // Created here and not by SQLite, which would use the default
    // permissions. The journal takes the permissions of this file.
    owner_only_options()
        .create_new(true)
        .open(&new)
        .map_err(unavailable)?;
    let connection = open_file(&new).map_err(failure)?;
    configure(&connection)
        .and_then(|()| rewrite_when_needed(&connection))
        .and_then(|()| begin_a_run(&connection))
        .map_err(failure)?;
    drop(connection);
    fs::rename(&new, file).map_err(unavailable)
}

/// Marks the store with a number that no other copy of it has, before this
/// process or anybody can change it: a journal that is left behind then tells
/// which store it is of (`journal`). What a start writes before this, the
/// migrations and the rewriting, gives the same from the same store, so there
/// it does no harm that the number is still the one of the last run.
fn begin_a_run(connection: &Connection) -> rusqlite::Result<()> {
    let random = Uuid::new_v4().into_bytes();
    // Never zero, which is a store that has none.
    let run = i32::from_be_bytes([random[0], random[1], random[2], random[3]]) | 1;
    connection.pragma_update(None, "application_id", run)
}

/// SQLite undoes a journal in the store as soon as it reads it, whatever store
/// that is. So this comes first, and only after a process that was killed is
/// there anything to do:
///
/// - it is of this store: both are tried on a copy, and when that is whole
///   SQLite undoes it in the store;
/// - it is certain that it is not, or that it was never used: the store opens
///   as it is, and the journal is removed when the store is whole without it.
///   It holds movements of another store and has no use here; kept, it would
///   only be a copy of them that no deletion reaches;
/// - nobody can tell: the start is refused.
///
/// Refused, the store and the journal stay as they are.
fn settle_the_journal(file: &Path) -> Result<(), MigrationError> {
    let journal = journal_of(file);
    let unavailable = |_: io::Error| StoreFailure::Unavailable;
    if fs::symlink_metadata(&journal).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
        return Ok(());
    }
    let belongs = match journal::verdict(&journal, file).map_err(unavailable)? {
        Verdict::Belongs => true,
        Verdict::NotNeeded => false,
        Verdict::Unknown => return Err(MigrationError::JournalUncertain),
    };
    let copy = migrations::partial_copy_path(file);
    let check_a_copy = || -> Result<(), MigrationError> {
        migrations::remove_partial_copy(file).map_err(unavailable)?;
        migrations::write_copy(file, &copy).map_err(unavailable)?;
        if belongs {
            migrations::write_copy(&journal, &journal_of(&copy)).map_err(unavailable)?;
        }
        check_whole(&open_file(&copy).map_err(failure)?, &copy)
    };
    let checked = check_a_copy();
    // It holds what the store holds. The next start tries again.
    let removed = migrations::remove_partial_copy(file).map_err(unavailable);
    checked?;
    removed?;
    if !belongs {
        fs::remove_file(&journal).map_err(unavailable)?;
        logging::log(Event::Warning, &[Field::Cause(Cause::JournalNotNeeded)]);
    }
    Ok(())
}

/// Refuses a store that is not whole, without a change in it.
fn check_whole(connection: &Connection, file: &Path) -> Result<(), MigrationError> {
    let damaged_or = |error: rusqlite::Error| match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseCorrupt) => MigrationError::Damaged,
        _ => failure(error).into(),
    };
    let first: String = connection
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .map_err(damaged_or)?;
    // SQLite takes what is missing from the last page for zeros, and a file of
    // no bytes for a new store.
    let end = end_of_the_store(connection).map_err(damaged_or)?;
    let length = fs::metadata(file)
        .map_err(|_| StoreFailure::Unavailable)?
        .len();
    if first != "ok" || end == 0 || length < end {
        return Err(MigrationError::Damaged);
    }
    Ok(())
}

fn open_file(file: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        file,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

fn configure(connection: &Connection) -> rusqlite::Result<()> {
    set_foreign_keys(connection, true)?;
    // What is deleted is overwritten.
    connection.pragma_update_and_check(None, "secure_delete", true, |_| Ok(()))?;
    // No second file holds recent data, neither beside the store nor in the
    // temporary folder of the system.
    connection.pragma_update_and_check(None, "journal_mode", "DELETE", |_| Ok(()))?;
    connection.pragma_update(None, "temp_store", "MEMORY")?;
    // The file is written only by a commit, so work that is undone or cut off
    // before it leaves nothing there. The changes wait in memory.
    connection.pragma_update(None, "cache_spill", "OFF")
}

/// Every commit gives the pages it freed back to the file system. A commit
/// that fails or is cut off is undone from the journal, which restores the
/// pages in use and cuts the ones added, but knows nothing of a page that was
/// free: what was written there would stay, in a store that does not show it.
/// A store that is new, or made before this setting, is rewritten once, which
/// also cleans it. Only then: setting it writes to the file.
///
/// Also rewritten is a store whose data was all deleted: by the deletion and,
/// when that was cut off, by the next start.
fn rewrite_when_needed(connection: &Connection) -> rusqlite::Result<()> {
    const FULL: i64 = 1;
    let number = |name: &str| connection.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
    if number("auto_vacuum")? != FULL || number("user_version")? == TO_BE_REWRITTEN {
        connection.execute_batch("PRAGMA auto_vacuum = FULL; VACUUM; PRAGMA user_version = 0;")?;
    }
    Ok(())
}

/// The `user_version` of a store that waits to be rewritten. The number is the
/// one SQLite keeps for the application, and nothing else uses it.
const TO_BE_REWRITTEN: i64 = 1;

/// SQLite removes the journal of a commit and then cuts the file, so a process
/// killed in between leaves what was deleted after the end of the store, where
/// nothing looks at it again (C15). The file is cut there, and only there:
///
/// - the size is the one SQLite gives after it has read the store, which undoes
///   a journal left behind. Before that the size may be one that was undone;
/// - nothing else can write meanwhile, and no journal is left that SQLite did
///   not undo;
/// - every page in use is before the end. A store that is damaged may say that
///   it is smaller than it is, and somebody may still want to recover it.
///
/// In any doubt the file stays as it is. One that is not longer is not touched.
fn cut_at_the_end(
    connection: &mut Connection,
    file: &Path,
    cut: impl FnOnce(&File, u64) -> io::Result<()>,
) -> Result<(), StoreFailure> {
    let unavailable = |_: io::Error| StoreFailure::Unavailable;
    let end = end_of_the_store(connection).map_err(failure)?;
    if fs::metadata(file).map_err(unavailable)?.len() <= end {
        return Ok(());
    }
    let alone = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(failure)?;
    let end = end_of_the_store(&alone).map_err(failure)?;
    let text = |name: &str| -> Result<String, StoreFailure> {
        alone
            .pragma_query_value(None, name, |row| row.get(0))
            .map_err(failure)
    };
    let is_certain = end > 0
        && text("journal_mode")? == "delete"
        && !journal_of(file).try_exists().map_err(unavailable)?
        && text("quick_check")? == "ok";
    if !is_certain {
        return Err(StoreFailure::Unavailable);
    }
    // On most systems closing this file ends the locks of the transaction, so
    // it is open until the cut is done.
    let store = owner_only_options().open(file).map_err(unavailable)?;
    if store.metadata().map_err(unavailable)?.len() > end {
        cut(&store, end).map_err(unavailable)?;
    }
    Ok(())
}

/// Where the last page of the store ends. Reading it undoes what a journal
/// left behind says.
fn end_of_the_store(connection: &Connection) -> rusqlite::Result<u64> {
    connection.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))?;
    let number = |name: &str| connection.pragma_query_value(None, name, |row| row.get::<_, u32>(0));
    Ok(u64::from(number("page_count")?) * u64::from(number("page_size")?))
}

fn journal_of(store_file: &Path) -> PathBuf {
    let mut journal = store_file.as_os_str().to_owned();
    journal.push("-journal");
    PathBuf::from(journal)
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

/// Whether two stores are the same apart from what each start writes: the run
/// and the change counter, which SQLite keeps twice.
#[cfg(test)]
pub fn is_same_data(one: &[u8], other: &[u8]) -> bool {
    let without = |store: &[u8]| {
        let mut store = store.to_vec();
        for place in [24, 68, 92] {
            store[place..place + 4].fill(0);
        }
        store
    };
    without(one) == without(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connect(file: &Path) -> rusqlite::Result<Connection> {
        let connection = open_file(file)?;
        configure(&connection)?;
        Ok(connection)
    }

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

    // SP-021, Behavior 4: the rest needs links, and is in `sp021_link.rs`.
    #[test]
    fn sp021_the_path_of_a_real_file_has_the_usual_form() {
        let usual = without_verbatim_prefix;
        assert_eq!(usual(r"\\?\C:\Dados\a.sqlite"), Some(r"C:\Dados\a.sqlite"));
        assert_eq!(usual(r"\\?\UNC\servidor\a.sqlite"), None);
        assert_eq!(usual(r"C:\Dados\a.sqlite"), None);
        assert_eq!(usual("/dados/a.sqlite"), None);
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(STORE_FILE_NAME);
        assert_eq!(real_file_of(&file), None);
        std::fs::write(&file, "x").unwrap();
        assert_eq!(real_file_of(&file), None, "an ordinary file");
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
        assert!(is_same_data(&content(), &cleaned), "only once");
    }

    /// A folder with a store of many pages, `lost` markers of which were
    /// deleted, and what the store had before that.
    fn with_a_deletion() -> (tempfile::TempDir, Vec<u8>) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        let run = |sql: &str| {
            let run = |unit: &UnitOfWork<'_>| unit.connection().execute(sql, []).map_err(failure);
            store.unit_of_work(run).unwrap();
        };
        run("WITH RECURSIVE numbers (n) AS
                 (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < 2000)
             INSERT INTO things SELECT printf('KEPT %0300d', n) FROM numbers");
        run("WITH RECURSIVE numbers (n) AS
                 (SELECT 1 UNION ALL SELECT n + 1 FROM numbers WHERE n < 2000)
             INSERT INTO things SELECT printf('MARKER %0300d', n) FROM numbers");
        let before = std::fs::read(folder.path().join(STORE_FILE_NAME)).unwrap();
        run("DELETE FROM things WHERE name LIKE 'MARKER%'");
        (folder, before)
    }

    fn append(file: &Path, bytes: &[u8]) {
        let mut store = std::fs::OpenOptions::new().append(true).open(file).unwrap();
        std::io::Write::write_all(&mut store, bytes).unwrap();
    }

    // SP-018/TC-6
    #[test]
    fn sp018_tc6_what_is_after_the_end_is_cut_and_nothing_else() {
        let (folder, before) = with_a_deletion();
        let file = folder.path().join(STORE_FILE_NAME);
        let whole = std::fs::read(&file).unwrap();
        let after_the_end = &before[whole.len()..];
        assert!(after_the_end.windows(6).any(|part| part == b"MARKER"));
        for length in [0, 1, 511, 4_095, 4_096, 4_097, after_the_end.len()] {
            append(&file, &after_the_end[..length]);
            let store = Store::open(folder.path(), ONE_TABLE).unwrap();
            let cut = std::fs::read(&file).unwrap();
            assert!(is_same_data(&cut, &whole), "{length} bytes");
            assert_eq!(names(&store), 2_000);
        }
        // It goes on being a store that can be written.
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        store.unit_of_work(insert).unwrap();
        assert_eq!(names(&store), 2_001);
        drop(store);
        assert_eq!(quick_check(&file), "ok");
    }

    fn quick_check(file: &Path) -> String {
        Connection::open(file)
            .unwrap()
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap()
    }

    // SP-018/TC-6: with a journal, the store says a size that is not its own.
    // It is undone first, or the end of the store would be lost.
    #[test]
    fn sp018_tc6_a_journal_left_behind_is_undone_before_the_cut() {
        for tail in [0, 5_000] {
            let (folder, _) = with_a_deletion();
            let file = folder.path().join(STORE_FILE_NAME);
            let whole = std::fs::read(&file).unwrap();
            let cut_off = tempfile::tempdir().unwrap();
            let copy = cut_off.path().join(STORE_FILE_NAME);
            // Another deletion, as it is on the disk just before its journal
            // goes: written, and the file not yet cut.
            let mut connection = connect(&file).unwrap();
            connection.pragma_update(None, "cache_spill", "ON").unwrap();
            let half = connection.transaction().unwrap();
            half.execute("DELETE FROM things WHERE rowid > 100", [])
                .unwrap();
            half.prepare("PRAGMA incremental_vacuum")
                .unwrap()
                .query_map([], |_| Ok(()))
                .unwrap()
                .collect::<rusqlite::Result<()>>()
                .unwrap();
            half.cache_flush().unwrap();
            let journal = "bank-classifier.sqlite-journal";
            std::fs::copy(folder.path().join(journal), cut_off.path().join(journal)).unwrap();
            // The first page is written by the commit alone.
            let not_yet_cut = std::fs::read(&file).unwrap();
            half.commit().unwrap();
            let mut written = std::fs::read(&file).unwrap();
            written.extend(&not_yet_cut[written.len()..]);
            std::fs::write(&copy, &written).unwrap();
            let pages = u32::from_be_bytes(written[28..32].try_into().unwrap());
            assert!(u64::from(pages) * 4_096 < whole.len() as u64 / 2, "{pages}");
            append(&copy, &vec![b'x'; tail]);

            let store = Store::open(cut_off.path(), ONE_TABLE).unwrap();
            let undone = std::fs::read(&copy).unwrap();
            assert!(is_same_data(&undone, &whole), "{tail}");
            assert_eq!(names(&store), 2_000);
        }
    }

    // SP-018/TC-6: a number in the store that is damaged must not cost a page.
    #[test]
    fn sp018_a_store_that_says_less_than_it_holds_is_not_cut() {
        let (folder, _) = with_a_deletion();
        let file = folder.path().join(STORE_FILE_NAME);
        let whole = std::fs::read(&file).unwrap();
        let pages = u32::from_be_bytes(whole[28..32].try_into().unwrap());
        for said in [1, pages / 2, pages - 1] {
            let mut damaged = whole.clone();
            damaged[28..32].copy_from_slice(&said.to_be_bytes());
            std::fs::write(&file, &damaged).unwrap();
            let _ = Store::open(folder.path(), ONE_TABLE);
            assert!(std::fs::read(&file).unwrap() == damaged, "{said}");
        }
    }

    // SP-018, Behavior 4: in every doubt the file stays as it is.
    #[test]
    fn sp018_a_store_that_cannot_be_cut_stays_and_works() {
        let (folder, _) = with_a_deletion();
        let file = folder.path().join(STORE_FILE_NAME);
        append(&file, b"after the end");
        let longer = std::fs::read(&file).unwrap();
        let is_as_it_was = || std::fs::read(&file).unwrap() == longer;
        let cut = |connection: &mut Connection| {
            cut_at_the_end(connection, &file, |file, end| {
                file.set_len(end)?;
                file.sync_all()
            })
        };

        // The system refuses.
        let mut connection = connect(&file).unwrap();
        let refused = cut_at_the_end(&mut connection, &file, |_, _| {
            Err(std::io::ErrorKind::PermissionDenied.into())
        });
        assert_eq!(refused, Err(StoreFailure::Unavailable));
        assert!(is_as_it_was());

        // Another program is writing in it.
        connection.busy_timeout(std::time::Duration::ZERO).unwrap();
        let other = Connection::open(&file).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert_eq!(cut(&mut connection), Err(StoreFailure::Unavailable));
        assert!(is_as_it_was());
        other.execute_batch("ROLLBACK").unwrap();

        // A journal that SQLite did not undo.
        let journal = folder.path().join("bank-classifier.sqlite-journal");
        std::fs::write(&journal, [0; 600]).unwrap();
        assert_eq!(cut(&mut connection), Err(StoreFailure::Unavailable));
        assert!(is_as_it_was());
        std::fs::remove_file(&journal).unwrap();

        // The size is of a store with another kind of journal.
        connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .unwrap();
        let length = std::fs::metadata(&file).unwrap().len();
        assert_eq!(cut(&mut connection), Err(StoreFailure::Unavailable));
        assert_eq!(std::fs::metadata(&file).unwrap().len(), length);
        connection
            .pragma_update_and_check(None, "journal_mode", "DELETE", |_| Ok(()))
            .unwrap();
        drop(connection);
        assert_eq!(quick_check(&file), "ok");

        // Without any of them it is cut.
        let store = Store::open(folder.path(), ONE_TABLE).unwrap();
        assert_eq!(names(&store), 2_000);
        let end = store.lock().query_row(
            "SELECT page_count * page_size FROM pragma_page_count, pragma_page_size",
            [],
            |row| row.get(0),
        );
        assert_eq!(Ok(std::fs::metadata(&file).unwrap().len() as i64), end);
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
