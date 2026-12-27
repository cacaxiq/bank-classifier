//! The migrations runner: numbered plain-SQL files inside the executable,
//! forward-only, applied at start-up (SP-002, Behavior 2).

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use bank_classifier_core::ports::StoreFailure;
use rusqlite::Connection;

use super::files::{owner_only_options, remove_if_present};
use super::store::failure;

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

/// Why the store is not ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationError {
    /// The store itself failed, before or between migrations.
    Store(StoreFailure),
    /// This migration failed and was rolled back.
    Migration(u32),
}

impl From<StoreFailure> for MigrationError {
    fn from(failure: StoreFailure) -> Self {
        MigrationError::Store(failure)
    }
}

/// Applies what is pending, each migration in one transaction together with
/// its record. `existing` is the store file when it was there before this
/// start: it is copied first when anything is pending.
pub fn apply(
    connection: &mut Connection,
    migrations: &[Migration],
    existing: Option<&PathBuf>,
) -> Result<(), MigrationError> {
    let applied = applied_versions(connection).map_err(failure)?;
    let pending: Vec<_> = migrations
        .iter()
        .filter(|migration| !applied.contains(&migration.version))
        .collect();
    if pending.is_empty() {
        return Ok(());
    }
    if let Some(store_file) = existing {
        // Reading the versions has rolled back what a crash left half done,
        // and nothing is being written, so the file is whole.
        copy_before_migration(store_file).map_err(|_| StoreFailure::Unavailable)?;
    }
    for migration in pending {
        apply_one(connection, migration)
            .map_err(|_| MigrationError::Migration(migration.version))?;
    }
    Ok(())
}

fn applied_versions(connection: &Connection) -> rusqlite::Result<Vec<u32>> {
    if !connection.table_exists(None, "applied_migrations")? {
        return Ok(Vec::new());
    }
    connection
        .prepare("SELECT version FROM applied_migrations")?
        .query_map([], |row| row.get(0))?
        .collect()
}

fn apply_one(connection: &mut Connection, migration: &Migration) -> rusqlite::Result<()> {
    let transaction = connection.transaction()?;
    transaction.execute_batch(
        "CREATE TABLE IF NOT EXISTS applied_migrations (
            version    INTEGER NOT NULL PRIMARY KEY,
            applied_at TEXT    NOT NULL
        ) STRICT;",
    )?;
    transaction.execute_batch(migration.sql)?;
    transaction.execute(
        "INSERT INTO applied_migrations (version, applied_at)
         VALUES (?1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        [migration.version],
    )?;
    transaction.commit()
}

/// One generation, beside the store, for the owner only.
fn copy_before_migration(store_file: &Path) -> io::Result<()> {
    let mut name = store_file.as_os_str().to_owned();
    name.push(".before-migration");
    let copy = PathBuf::from(name);
    remove_if_present(&copy)?;
    let mut target = owner_only_options().create_new(true).open(copy)?;
    io::copy(&mut File::open(store_file)?, &mut target)?;
    // On the disk before the migration touches the store.
    target.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::store::{Store, STORE_FILE_NAME};

    const FIRST: Migration = Migration {
        version: 1,
        sql: "CREATE TABLE things (name TEXT NOT NULL) STRICT;",
    };
    const BROKEN: Migration = Migration {
        version: 2,
        sql: "INSERT INTO things VALUES ('half done'); CREATE TABLE things (name TEXT);",
    };

    #[test]
    fn versions_are_numbered_from_one_without_gaps() {
        let versions: Vec<_> = MIGRATIONS.iter().map(|one| one.version).collect();
        let expected: Vec<_> = (1..=MIGRATIONS.len() as u32).collect();
        assert_eq!(versions, expected);
    }

    // SP-002/TC-2
    #[test]
    fn sp002_tc2_a_failing_migration_leaves_the_store_and_says_its_number() {
        let folder = tempfile::tempdir().unwrap();
        let store_file = folder.path().join(STORE_FILE_NAME);
        let copy = folder
            .path()
            .join("bank-classifier.sqlite.before-migration");
        drop(Store::open(folder.path(), &[FIRST]).unwrap());
        assert!(!copy.exists(), "a new store has nothing to copy");
        drop(Store::open(folder.path(), &[FIRST]).unwrap());
        assert!(!copy.exists(), "nothing pending, nothing copied");
        let before = std::fs::read(&store_file).unwrap();

        std::fs::write(&copy, "an older copy").unwrap();
        let refused = Store::open(folder.path(), &[FIRST, BROKEN]).err();
        assert_eq!(refused, Some(MigrationError::Migration(2)));
        assert_eq!(std::fs::read(&store_file).unwrap(), before);
        assert_eq!(std::fs::read(&copy).unwrap(), before);
    }
}
