use super::matching::RuleMatcher;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::events::TransactionsImported;
use crate::ports::StoreFailure;
use crate::shared::{Direction, OwnerId};

/// The category of a transaction, and what decided it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryAssignment {
    pub transaction_id: String,
    pub category_id: String,
    pub source: AssignmentSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignmentSource {
    /// The person; no rule ever changes the category. Never with the
    /// uncategorized one, but for what an earlier version stored (ADR 0017).
    Manual,
    /// This rule; the category is the one of the rule.
    Rule { rule_id: String },
    /// Nothing decided: the uncategorized category.
    Default,
}

/// Which transactions still have what decided them, when all those of a
/// category are given to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptSources {
    /// Their rules go with them.
    All,
    ByHand,
    None,
}

/// The assignments kept in the store, one per transaction.
pub trait AssignmentRepository {
    /// Gives a category to transactions that have none; one that has a
    /// category keeps it.
    fn assign_missing(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure>;
    /// Gives a category to transactions whatever they have now.
    fn replace(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure>;
    /// What each of these transactions has now, in the same order. They are
    /// transactions of the owner who asks.
    fn current(
        &self,
        transactions: Vec<TransactionText>,
    ) -> Result<Vec<AssignedTransaction>, StoreFailure>;
    /// The ids of the transactions whose category comes from this rule.
    fn decided_by(&self, rule_id: &str) -> Result<Vec<String>, StoreFailure>;
    /// Gives all that is of one category to another; how many. Those whose
    /// source is not kept are `Default`.
    fn move_all(
        &self,
        from_category: &str,
        to_category: &str,
        kept: KeptSources,
    ) -> Result<u32, StoreFailure>;
}

/// What a rule looks at in a transaction.
pub struct TransactionText {
    pub transaction_id: String,
    /// As it is shown.
    pub description: String,
    pub normalized_description: String,
    pub direction: Direction,
}

/// A transaction with the category it has now.
pub struct AssignedTransaction {
    pub text: TransactionText,
    pub category_id: String,
    pub source: AssignmentSource,
}

/// What Categorization asks of Importing about transactions.
pub trait TransactionLookup {
    /// The transactions of the owner among these.
    fn find(
        &self,
        owner: &OwnerId,
        transaction_ids: &[String],
    ) -> Result<Vec<TransactionText>, StoreFailure>;

    /// The transactions of the owner whose normalized description contains
    /// this normalized text.
    fn containing(
        &self,
        owner: &OwnerId,
        normalized_text: &str,
    ) -> Result<Vec<TransactionText>, StoreFailure>;
}

/// Handles `TransactionsImported`: from the moment it is imported, every
/// transaction has a category, given by the rules of the owner. Handling the
/// same event again changes nothing.
pub struct AssignCategories<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
}

impl AssignCategories<'_> {
    pub fn handle(&self, event: &TransactionsImported) -> Result<(), StoreFailure> {
        let uncategorized = self.categories.uncategorized_id(&event.owner)?;
        let matcher = RuleMatcher::new(self.rules.list(&event.owner)?);
        let assignments: Vec<_> = self
            .transactions
            .find(&event.owner, &event.transaction_ids)?
            .into_iter()
            .map(|transaction| matcher.assign(&transaction, &uncategorized))
            .collect();
        self.assignments.assign_missing(&assignments)
    }
}
