//! The facts one context tells the others (architecture 3.3). They carry
//! identifiers, never descriptions or amounts.

use time::OffsetDateTime;

use crate::ports::StoreFailure;
use crate::shared::OwnerId;

/// An import was stored. Every transaction in it needs a category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionsImported {
    pub owner: OwnerId,
    pub account_id: String,
    pub import_id: String,
    pub transaction_ids: Vec<String>,
    pub occurred_at: OffsetDateTime,
}

/// Delivers an event to who consumes it, in the unit of work of who raised
/// it: a failure there undoes both.
pub trait EventPublisher {
    fn publish(&self, event: &TransactionsImported) -> Result<(), StoreFailure>;
}
