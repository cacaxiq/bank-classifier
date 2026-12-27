//! A file that was imported into another account already: nobody notices the
//! wrong account by the figures, which count every movement twice.

use std::collections::HashMap;

use super::duplicates::{divide, MovementKey};
use super::import::{dates_of, ImportRepository};
use super::money_in::side;
use super::row::StatementRow;
use super::use_cases::AccountRepository;
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{Direction, OwnerId};

/// The other account that has most rows of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundElsewhere {
    pub account_id: String,
    pub account_name: String,
    /// Rows of the file that are there and not in the account of the import.
    pub row_count: usize,
    /// All the rows of the file that were read.
    pub file_row_count: usize,
}

/// Looks for the rows of a file in the other accounts of the current owner.
pub struct FindElsewhere<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub imports: &'a dyn ImportRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl FindElsewhere<'_> {
    pub fn run(
        &self,
        account_id: &str,
        rows: &[StatementRow],
    ) -> Result<Option<FoundElsewhere>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        find_elsewhere(self.accounts, self.imports, &owner, account_id, rows)
    }
}

/// The account with the most rows, when they are more than half of the file.
pub(super) fn find_elsewhere(
    accounts: &dyn AccountRepository,
    imports: &dyn ImportRepository,
    owner: &OwnerId,
    account_id: &str,
    rows: &[StatementRow],
) -> Result<Option<FoundElsewhere>, StoreFailure> {
    let Some(dates) = dates_of(rows) else {
        return Ok(None);
    };
    // What this account holds is not added again, wherever else it is.
    let held = imports.held(owner, account_id, dates.clone())?;
    let (_, new_rows) = divide(rows, held);
    let mut found: Option<FoundElsewhere> = None;
    for account in accounts.list(owner)? {
        if account.id == account_id || account.transaction_count == 0 {
            continue;
        }
        let held = imports.held(owner, &account.id, dates.clone())?;
        let row_count = count_there(&new_rows, &held);
        let most = found.as_ref().map_or(0, |found| found.row_count);
        if row_count * 2 > rows.len() && row_count > most {
            found = Some(FoundElsewhere {
                account_id: account.id,
                account_name: account.name,
                row_count,
                file_row_count: rows.len(),
            });
        }
    }
    Ok(found)
}

/// How many rows the other account holds, as they were read or with the
/// contrary sign. With the contrary sign, payments of a card and transfers
/// between own accounts are the two sides of one movement and not the same
/// file: rows of one side only are not counted.
fn count_there(rows: &[StatementRow], held: &HashMap<MovementKey, u32>) -> usize {
    let (as_read, _) = divide(rows, held.clone());
    let contrary: Vec<_> = rows.iter().map(StatementRow::inverted).collect();
    let (contrary, _) = divide(&contrary, held.clone());
    let has = |direction| contrary.iter().any(|row| side(row) == Some(direction));
    if has(Direction::In) && has(Direction::Out) {
        as_read.len().max(contrary.len())
    } else {
        as_read.len()
    }
}
