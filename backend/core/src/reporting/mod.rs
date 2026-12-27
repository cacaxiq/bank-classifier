//! Reporting: the list of transactions and the figures calculated from it.
//! It reads one row per transaction, with its category, and writes nothing.

mod summary;
mod transactions;

pub use summary::{
    CategoryAmount, CategoryTotal, GetSummary, MovementTotals, Summary, SummaryFilter,
};
pub use transactions::{
    AssignmentSource, CategorizedTransaction, CountedAs, GetTransaction, ListTransactions, Page,
    TransactionFilter, TransactionPage,
};

use crate::ports::StoreFailure;
use crate::shared::OwnerId;

/// The read model: every transaction with its category. Every method sees one
/// owner only.
pub trait CategorizedTransactionReader {
    /// Newest movement first, then in the order of the file.
    fn page(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
        page: Page,
    ) -> Result<TransactionPage, StoreFailure>;

    /// One transaction of the owner.
    fn find(
        &self,
        owner: &OwnerId,
        transaction_id: &str,
    ) -> Result<Option<CategorizedTransaction>, StoreFailure>;

    /// What moved in each category, money in and money out apart.
    fn amounts(
        &self,
        owner: &OwnerId,
        filter: &SummaryFilter,
    ) -> Result<Vec<CategoryAmount>, StoreFailure>;
}
