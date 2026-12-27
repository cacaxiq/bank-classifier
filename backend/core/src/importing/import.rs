//! Storing an import (SP-003, Behavior 7).

use thiserror::Error;
use time::{Date, OffsetDateTime};

use super::statement_file::ReadStatement;
use super::use_cases::AccountRepository;
use crate::events::{EventPublisher, TransactionsImported};
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::{normalize, Money, OwnerId};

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

/// The imports kept in the store, with their transactions.
pub trait ImportRepository {
    fn insert(&self, import: &Import, transactions: &[Transaction]) -> Result<(), StoreFailure>;
}

/// The second half of an import: stores what was read from the file. Runs in
/// one unit of work, so either all of it is kept or nothing is.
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ImportStatementFileError {
    #[error("the owner has no such account")]
    AccountUnknown,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

impl ImportStatementFile<'_> {
    pub fn run(
        &self,
        account_id: &str,
        file_name: &str,
        statement: &ReadStatement,
    ) -> Result<StoredImport, ImportStatementFileError> {
        let owner = self.current_owner.current_owner();
        let account_name = self
            .accounts
            .find_name(&owner, account_id)?
            .ok_or(ImportStatementFileError::AccountUnknown)?;
        let import = Import {
            id: self.ids.new_id(),
            owner: owner.clone(),
            account_id: account_id.to_string(),
            file_name: file_name.to_string(),
            imported_at: self.clock.now(),
            added_count: count(statement.rows.len()),
            skipped_count: 0,
            rejected_count: count(statement.rejected.len()),
        };
        let transactions: Vec<_> = statement
            .rows
            .iter()
            .map(|row| Transaction {
                id: self.ids.new_id(),
                owner: owner.clone(),
                account_id: import.account_id.clone(),
                import_id: import.id.clone(),
                row_number: row.number,
                movement_date: row.movement_date,
                description: row.description.clone(),
                normalized_description: normalize(&row.description),
                amount: row.amount,
            })
            .collect();
        self.imports.insert(&import, &transactions)?;
        self.events.publish(&TransactionsImported {
            owner,
            account_id: import.account_id.clone(),
            import_id: import.id.clone(),
            transaction_ids: transactions.into_iter().map(|one| one.id).collect(),
            occurred_at: import.imported_at,
        })?;
        Ok(StoredImport {
            import,
            account_name,
        })
    }
}

/// The reader accepts far fewer lines than this can hold.
fn count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}
