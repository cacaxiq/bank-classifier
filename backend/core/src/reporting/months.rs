//! The months that have something to report.

use super::CategorizedTransactionReader;
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::Month;

/// The months of the current owner with at least one transaction, of any kind.
pub struct ListMonthsWithData<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListMonthsWithData<'_> {
    /// The newest first; of one account when it is given.
    pub fn run(&self, account_id: Option<&str>) -> Result<Vec<Month>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        self.transactions.months(&owner, account_id)
    }
}
