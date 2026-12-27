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
    /// This rule; the category is the one of the rule.
    Rule { rule_id: String },
    /// Nothing decided: the uncategorized category.
    Default,
}

/// The assignments kept in the store, one per transaction.
pub trait AssignmentRepository {
    /// Gives a category to transactions that have none; one that has a
    /// category keeps it.
    fn assign_missing(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure>;
}

/// What a rule looks at in a transaction.
pub struct TransactionText {
    pub transaction_id: String,
    pub normalized_description: String,
    pub direction: Direction,
}

/// What Categorization asks of Importing about transactions.
pub trait TransactionLookup {
    /// The transactions of the owner among these.
    fn find(
        &self,
        owner: &OwnerId,
        transaction_ids: &[String],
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
            .map(|transaction| {
                let deciding =
                    matcher.deciding(&transaction.normalized_description, transaction.direction);
                let (category_id, source) = match deciding {
                    Some(rule) => (
                        rule.category_id.clone(),
                        AssignmentSource::Rule {
                            rule_id: rule.id.clone(),
                        },
                    ),
                    None => (uncategorized.clone(), AssignmentSource::Default),
                };
                CategoryAssignment {
                    transaction_id: transaction.transaction_id,
                    category_id,
                    source,
                }
            })
            .collect();
        self.assignments.assign_missing(&assignments)
    }
}
