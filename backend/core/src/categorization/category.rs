use crate::shared::OwnerId;

/// Where a transaction is counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub owner: OwnerId,
    pub name: String,
    pub kind: CategoryKind,
    /// Only with kind `Spending`: bills, installments, loans.
    pub fixed_commitment: bool,
}

/// Decides how a category counts in the totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryKind {
    Income,
    Spending,
    InternalTransfer,
    Uncategorized,
}

impl CategoryKind {
    /// The uncategorized category is the only one the product needs to exist.
    pub fn is_system(self) -> bool {
        self == CategoryKind::Uncategorized
    }
}

/// A category as it is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySummary {
    pub id: String,
    pub name: String,
    pub kind: CategoryKind,
    pub fixed_commitment: bool,
    pub transaction_count: u32,
    pub rule_count: u32,
}
