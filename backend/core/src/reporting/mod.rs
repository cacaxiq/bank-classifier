//! Reporting: the list of transactions and the figures calculated from it.
//! It reads one row per transaction, with its category, and writes nothing.

mod accounts_behind;
mod before_card;
mod card_payments;
mod evolution;
mod group_text;
mod groups;
mod months;
mod order;
mod summary;
mod transactions;

pub use accounts_behind::{Account, AccountBehind};
pub use card_payments::{CardPayment, NamedCard, OlderCardPayments, TransferFound};
pub use evolution::{Evolution, EvolutionError, EvolutionPoint, GetEvolution};
pub use groups::{FindGroup, Group, GroupCategory, GroupPage, ListGroups};
pub use months::ListMonthsWithData;
pub use order::{ListedTransaction, TransactionOrder};
pub use summary::{
    CategoryAmount, CategoryTotal, GetSummary, MovementTotals, Summary, SummaryFilter,
};
pub use transactions::{
    AssignmentSource, CategorizedTransaction, CountedAs, GetTransaction, ListTransactions,
    TransactionFilter, TransactionPage,
};

use std::collections::BTreeMap;

use crate::categorization::CategoryKind;
use crate::ports::StoreFailure;
use crate::shared::{Month, OwnerId, Page};

/// The read model: every transaction with its category. Every method sees one
/// owner only.
pub trait CategorizedTransactionReader {
    /// Newest movement first, then in the order of the file. The group of the
    /// filter is not looked at, here and in `listed`: only the domain knows it.
    fn page(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
        page: Page,
    ) -> Result<TransactionPage, StoreFailure>;

    /// All that match, in the order of `page`, with only what another order
    /// and the groups look at.
    fn listed(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
    ) -> Result<Vec<ListedTransaction>, StoreFailure>;

    /// Those with at least one transaction, the newest first.
    fn months(&self, owner: &OwnerId, account_id: Option<&str>)
        -> Result<Vec<Month>, StoreFailure>;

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

    /// The same, apart for each month, in any order.
    fn amounts_by_month(
        &self,
        owner: &OwnerId,
        filter: &SummaryFilter,
    ) -> Result<Vec<(Month, CategoryAmount)>, StoreFailure>;

    /// Of a category of the owner, with movements or without.
    fn category_kind(
        &self,
        owner: &OwnerId,
        category_id: &str,
    ) -> Result<Option<CategoryKind>, StoreFailure>;

    /// Every account, those without movements too.
    fn accounts(&self, owner: &OwnerId) -> Result<Vec<Account>, StoreFailure>;

    /// Every movement in these categories, those of internal transfers only.
    fn transfers_in(
        &self,
        owner: &OwnerId,
        category_ids: &[&str],
    ) -> Result<Vec<TransferFound>, StoreFailure>;

    /// How many movements the checking accounts have, together, in each month
    /// with any.
    fn checking_movements(&self, owner: &OwnerId) -> Result<BTreeMap<Month, u32>, StoreFailure>;
}
