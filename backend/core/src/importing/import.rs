//! Storing an import (SP-003, Behavior 7), without the movements the account
//! already holds (SP-004, Behavior 8).

use std::collections::HashMap;
use std::ops::RangeInclusive;

use thiserror::Error;
use time::{Date, Duration, OffsetDateTime};

use super::duplicates::{divide, MovementKey};
use super::elsewhere::find_elsewhere;
use super::row::StatementRow;
use super::statement_file::ReadStatement;
use super::use_cases::AccountRepository;
use crate::events::{EventPublisher, TransactionsImported};
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::{normalize, Money, OwnerId, Page};

/// The record of a statement file that was imported. It does not change.
#[derive(Clone, PartialEq, Eq)]
pub struct Import {
    pub id: String,
    pub owner: OwnerId,
    pub account_id: String,
    pub file_name: String,
    pub imported_at: OffsetDateTime,
    pub added_count: u32,
    pub skipped_count: u32,
    pub rejected_count: u32,
}

/// A movement of an account, as the statement tells it. It does not change.
#[derive(Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: String,
    pub owner: OwnerId,
    pub account_id: String,
    pub import_id: String,
    pub row_number: u32,
    pub movement_date: Date,
    pub description: String,
    pub normalized_description: String,
    pub amount: Money,
}

/// What an account holds from one of its imports.
pub struct HeldByImport {
    pub import_id: String,
    pub file_name: String,
    pub imported_at: OffsetDateTime,
    pub held: HashMap<MovementKey, u32>,
}

/// The imports kept in the store, with their transactions.
pub trait ImportRepository {
    fn insert(&self, import: &Import, transactions: &[Transaction]) -> Result<(), StoreFailure>;

    /// How many equal transactions the account holds, for each set of equal
    /// ones with a movement date in `dates`.
    fn held(
        &self,
        owner: &OwnerId,
        account_id: &str,
        dates: RangeInclusive<Date>,
    ) -> Result<HashMap<MovementKey, u32>, StoreFailure>;

    /// The same, apart for each import of the account that has any, in the
    /// order of `page`.
    fn held_by_import(
        &self,
        owner: &OwnerId,
        account_id: &str,
        dates: RangeInclusive<Date>,
    ) -> Result<Vec<HeldByImport>, StoreFailure>;

    /// When the last import of the account was stored, by its own instant.
    fn last_instant(
        &self,
        owner: &OwnerId,
        account_id: &str,
    ) -> Result<Option<OffsetDateTime>, StoreFailure>;

    /// The newest first; of the same second, the later one first.
    fn page(&self, owner: &OwnerId, page: Page) -> Result<ImportPage, StoreFailure>;

    /// Removes an import with its transactions and their assignments, for
    /// good. How many transactions it had; nothing when the owner has no such
    /// import.
    fn delete(&self, owner: &OwnerId, id: &str) -> Result<Option<u32>, StoreFailure>;
}

/// The second half of an import: stores what was read from the file, and
/// remembers the mapping that was sent with it. Runs in one unit of work, so
/// either all of it is kept or nothing is.
pub struct ImportStatementFile<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub imports: &'a dyn ImportRepository,
    pub events: &'a dyn EventPublisher,
    pub current_owner: &'a dyn CurrentOwner,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdGenerator,
}

/// An import as it is told to the person.
pub struct StoredImport {
    pub import: Import,
    pub account_name: String,
    /// Those that exist now.
    pub transaction_count: u32,
}

pub struct ImportPage {
    pub items: Vec<StoredImport>,
    /// Of all the imports, not of the page.
    pub total_count: u32,
}

/// The imports of the current owner, the newest first.
pub struct ListImports<'a> {
    pub imports: &'a dyn ImportRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListImports<'_> {
    pub fn run(&self, page: Page) -> Result<ImportPage, StoreFailure> {
        self.imports.page(&self.current_owner.current_owner(), page)
    }
}

/// Removes an import of the current owner and exactly its transactions. Runs
/// in one unit of work. Rules stay, those made from its movements included; the
/// mapping of the account goes with the last import that used it.
pub struct DeleteImport<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub imports: &'a dyn ImportRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl DeleteImport<'_> {
    /// How many transactions were removed; nothing when there is no such
    /// import.
    pub fn run(&self, import_id: &str) -> Result<Option<u32>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let deleted = self.imports.delete(&owner, import_id)?;
        if deleted.is_some() {
            self.accounts.forget_unused_mappings(&owner)?;
        }
        Ok(deleted)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ImportStatementFileError {
    #[error("the owner has no such account")]
    AccountUnknown,
    #[error("most rows of the file are in another account, and nobody confirmed this one")]
    FoundElsewhere,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

impl ImportStatementFile<'_> {
    fn instant(
        &self,
        owner: &OwnerId,
        account_id: &str,
        statement: &ReadStatement,
    ) -> Result<OffsetDateTime, StoreFailure> {
        let known = self.accounts.find_reading(owner, account_id)?;
        let is_known = known
            .and_then(|account| account.mapping)
            .is_some_and(|known| known.is_the_same_choice(&statement.mapping));
        let last = self.imports.last_instant(owner, account_id)?;
        let brings_mapping = statement.is_mapping_sent && !is_known;
        Ok(instant_after(last, self.clock.now(), brings_mapping))
    }

    pub fn run(
        &self,
        account_id: &str,
        file_name: &str,
        statement: &ReadStatement,
        other_account_confirmed: bool,
    ) -> Result<StoredImport, ImportStatementFileError> {
        let owner = self.current_owner.current_owner();
        let account_name = self
            .accounts
            .find_name(&owner, account_id)?
            .ok_or(ImportStatementFileError::AccountUnknown)?;
        if !other_account_confirmed {
            let rows = &statement.rows;
            let found = find_elsewhere(self.accounts, self.imports, &owner, account_id, rows)?;
            if found.is_some_and(|found| found.needs_confirmation) {
                return Err(ImportStatementFileError::FoundElsewhere);
            }
        }
        let held = match dates_of(&statement.rows) {
            Some(dates) => self.imports.held(&owner, account_id, dates)?,
            None => HashMap::new(),
        };
        let (skipped, new_rows) = divide(&statement.rows, held);
        let import = Import {
            id: self.ids.new_id(),
            owner: owner.clone(),
            account_id: account_id.to_string(),
            file_name: file_name.to_string(),
            imported_at: self.instant(&owner, account_id, statement)?,
            added_count: count(new_rows.len()),
            skipped_count: count(skipped.len()),
            rejected_count: count(statement.rejected.len()),
        };
        let transactions: Vec<_> = new_rows
            .into_iter()
            .map(|row| Transaction {
                id: self.ids.new_id(),
                owner: owner.clone(),
                account_id: import.account_id.clone(),
                import_id: import.id.clone(),
                row_number: row.number,
                movement_date: row.movement_date,
                normalized_description: normalize(&row.description),
                description: row.description,
                amount: row.amount,
            })
            .collect();
        self.imports.insert(&import, &transactions)?;
        if statement.is_mapping_sent {
            match statement.not_remembered {
                None => self.accounts.remember_mapping(
                    &owner,
                    account_id,
                    &statement.mapping,
                    import.imported_at,
                )?,
                // The earlier one is not what the person chose now.
                Some(_) => self.accounts.forget_mapping(&owner, account_id)?,
            }
        }
        self.events.publish(&TransactionsImported {
            owner,
            account_id: import.account_id.clone(),
            import_id: import.id.clone(),
            transaction_ids: transactions.into_iter().map(|one| one.id).collect(),
            occurred_at: import.imported_at,
        })?;
        Ok(StoredImport {
            // Just stored: every transaction added is there.
            transaction_count: import.added_count,
            import,
            account_name,
        })
    }
}

/// How far ahead of the clock the last import can be for it to be a matter of
/// imports in a row, and not of a clock that was set back.
const IN_A_ROW: Duration = Duration::minutes(1);

/// The instant of an import, in whole seconds, as it is stored. An account
/// remembers its mapping since the import that brought it, and the imports from
/// then on are those read with it: so an import is never earlier than the last
/// one, and one that brings another mapping is always later.
fn instant_after(
    last: Option<OffsetDateTime>,
    now: OffsetDateTime,
    brings_mapping: bool,
) -> OffsetDateTime {
    let now = now - Duration::nanoseconds(i64::from(now.nanosecond()));
    match last {
        Some(last) if last >= now && last - now < IN_A_ROW => {
            last + Duration::seconds(i64::from(brings_mapping))
        }
        _ => now,
    }
}

/// From the oldest to the newest movement. The rows are in no known order.
pub(super) fn dates_of(rows: &[StatementRow]) -> Option<RangeInclusive<Date>> {
    let dates = || rows.iter().map(|row| row.movement_date);
    Some(dates().min()?..=dates().max()?)
}

/// The reader accepts far fewer lines than this can hold.
fn count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sp007_an_import_that_brings_a_mapping_is_later_than_the_ones_before() {
        let at = |millis: i64| OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(millis);
        let now = at(1_000_700);
        for (last, brings_mapping, expected) in [
            (None, true, 1_000_000),
            (Some(999_000), true, 1_000_000),
            // The same second.
            (Some(1_000_000), true, 1_001_000),
            (Some(1_000_000), false, 1_000_000),
            // Several in a row, each with another mapping.
            (Some(1_003_000), true, 1_004_000),
            (Some(1_003_000), false, 1_003_000),
            // The clock was set back.
            (Some(1_060_000), true, 1_000_000),
            (Some(9_000_000), false, 1_000_000),
        ] {
            let found = instant_after(last.map(at), now, brings_mapping);
            assert_eq!(found, at(expected), "{last:?} {brings_mapping}");
        }
    }
}
