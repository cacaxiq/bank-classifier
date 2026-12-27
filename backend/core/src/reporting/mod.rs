//! Reporting: the list of transactions and the figures calculated from it.
//! It reads one row per transaction, with its category, and writes nothing.

mod card_payments;
mod order;
mod summary;
mod transactions;

pub use card_payments::{Card, CardPayment, OlderCardPayments};
pub use order::{ListedTransaction, TransactionOrder};
pub use summary::{
    CategoryAmount, CategoryTotal, GetSummary, MovementTotals, Summary, SummaryFilter,
};
pub use transactions::{
    AssignmentSource, CategorizedTransaction, CountedAs, GetTransaction, ListTransactions,
    TransactionFilter, TransactionPage,
};

use crate::ports::StoreFailure;
use crate::shared::{OwnerId, Page};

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

    /// All that match, in the order of `page`, with only what another order
    /// looks at.
    fn listed(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
    ) -> Result<Vec<ListedTransaction>, StoreFailure>;

    /// The transactions of the owner among these, in the same order.
    fn find(
        &self,
        owner: &OwnerId,
        transaction_ids: &[String],
    ) -> Result<Vec<CategorizedTransaction>, StoreFailure>;

    /// What moved in each category, money in and money out apart.
    fn amounts(
        &self,
        owner: &OwnerId,
        filter: &SummaryFilter,
    ) -> Result<Vec<CategoryAmount>, StoreFailure>;

    /// The credit card accounts, those without movements too.
    fn cards(&self, owner: &OwnerId) -> Result<Vec<Card>, StoreFailure>;

    /// Every movement in the category with this name, when it is one of
    /// internal transfers.
    fn card_payments(
        &self,
        owner: &OwnerId,
        category_name: &str,
    ) -> Result<Vec<CardPayment>, StoreFailure>;
}
