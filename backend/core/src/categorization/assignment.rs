use super::use_cases::CategoryRepository;
use crate::events::TransactionsImported;
use crate::ports::StoreFailure;

/// The category of a transaction, and what decided it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryAssignment {
    pub transaction_id: String,
    pub category_id: String,
    pub source: AssignmentSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentSource {
    /// Nothing decided: the uncategorized category.
    Default,
}

/// The assignments kept in the store, one per transaction.
pub trait AssignmentRepository {
    /// Gives a category to transactions that have none; one that has a
    /// category keeps it.
    fn assign_missing(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure>;
}

/// Handles `TransactionsImported`: from the moment it is imported, every
/// transaction has a category. Handling the same event again changes nothing.
pub struct AssignCategories<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub assignments: &'a dyn AssignmentRepository,
}

impl AssignCategories<'_> {
    pub fn handle(&self, event: &TransactionsImported) -> Result<(), StoreFailure> {
        let uncategorized = self.categories.uncategorized_id(&event.owner)?;
        let assignments: Vec<_> = event
            .transaction_ids
            .iter()
            .map(|transaction_id| CategoryAssignment {
                transaction_id: transaction_id.clone(),
                category_id: uncategorized.clone(),
                source: AssignmentSource::Default,
            })
            .collect();
        self.assignments.assign_missing(&assignments)
    }
}
