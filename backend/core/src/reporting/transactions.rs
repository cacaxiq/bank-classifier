use time::Date;

use super::CategorizedTransactionReader;
use crate::categorization::CategoryKind;
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{Direction, Money, Month, OwnerId};

/// A transaction as it is listed.
#[derive(Clone, PartialEq, Eq)]
pub struct CategorizedTransaction {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub import_id: String,
    pub movement_date: Date,
    pub description: String,
    pub amount: Money,
    pub category_id: String,
    pub category_name: String,
    pub category_kind: CategoryKind,
    pub source: AssignmentSource,
}

/// What gave a transaction its category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentSource {
    Manual,
    Rule,
    Default,
}

/// Which transactions to list; what is absent does not limit them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransactionFilter {
    pub account_id: Option<String>,
    /// The first and the last month, both included.
    pub from: Option<Month>,
    pub to: Option<Month>,
    pub category_id: Option<String>,
    pub direction: Option<Direction>,
    pub fixed_commitment: Option<bool>,
    pub counted_as: Option<CountedAs>,
}

/// The transactions behind a total.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountedAs {
    Income,
    Spending,
    /// Income and spending: everything but internal transfers.
    Counted,
    InternalTransfer,
}

impl CountedAs {
    /// Whether a transaction with this category and this direction is behind
    /// the total. What nothing categorized counts by its sign.
    pub fn includes(self, kind: CategoryKind, direction: Direction) -> bool {
        let side = match (kind, direction) {
            (CategoryKind::Income, _) | (CategoryKind::Uncategorized, Direction::In) => {
                CountedAs::Income
            }
            (CategoryKind::Spending, _) | (CategoryKind::Uncategorized, Direction::Out) => {
                CountedAs::Spending
            }
            (CategoryKind::InternalTransfer, _) => CountedAs::InternalTransfer,
        };
        self == side || (self == CountedAs::Counted && side != CountedAs::InternalTransfer)
    }
}

/// A piece of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub limit: u32,
    pub offset: u32,
}

pub struct TransactionPage {
    pub items: Vec<CategorizedTransaction>,
    /// Of all that match, not of the page.
    pub total_count: u32,
    /// Of all that match, not of the page.
    pub sum: Money,
}

/// The transactions of the current owner that match a filter.
pub struct ListTransactions<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListTransactions<'_> {
    pub fn run(
        &self,
        filter: &TransactionFilter,
        page: Page,
    ) -> Result<TransactionPage, StoreFailure> {
        let owner: OwnerId = self.current_owner.current_owner();
        self.transactions.page(&owner, filter, page)
    }
}

/// One transaction of the current owner, as it is listed.
pub struct GetTransaction<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
}

impl GetTransaction<'_> {
    pub fn run(
        &self,
        transaction_id: &str,
    ) -> Result<Option<CategorizedTransaction>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        self.transactions.find(&owner, transaction_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_transaction_is_behind_exactly_one_of_the_three_totals() {
        use CategoryKind::{Income, InternalTransfer, Spending, Uncategorized};
        use Direction::{In, Out};
        for (kind, direction, expected) in [
            (Income, In, CountedAs::Income),
            // Corrected downwards; still the side of its category.
            (Income, Out, CountedAs::Income),
            // A refund.
            (Spending, In, CountedAs::Spending),
            (Spending, Out, CountedAs::Spending),
            (Uncategorized, In, CountedAs::Income),
            (Uncategorized, Out, CountedAs::Spending),
            (InternalTransfer, In, CountedAs::InternalTransfer),
            (InternalTransfer, Out, CountedAs::InternalTransfer),
        ] {
            for total in [
                CountedAs::Income,
                CountedAs::Spending,
                CountedAs::InternalTransfer,
            ] {
                let is_behind = total.includes(kind, direction);
                assert_eq!(is_behind, total == expected, "{kind:?} {direction:?}");
            }
            let is_counted = CountedAs::Counted.includes(kind, direction);
            assert_eq!(is_counted, kind != InternalTransfer);
        }
    }
}
