//! What every context asks of the outside, whatever its own ports are.

use thiserror::Error;
use time::OffsetDateTime;

use crate::shared::OwnerId;

/// Why the store could not do what it was asked. A closed set: the message of
/// the library that failed may hold personal data, so it stops at the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StoreFailure {
    /// The store cannot be opened, read or written.
    #[error("the store is unavailable")]
    Unavailable,
    /// A constraint of the schema refused the change.
    #[error("a constraint of the store refused the change")]
    ConstraintFailed,
    /// Anything else the store refused.
    #[error("the store refused the operation")]
    Failed,
}

/// Who is asking. In the MVP always the one local owner; later the signed-in
/// person (ADR 0004).
pub trait CurrentOwner {
    fn current_owner(&self) -> OwnerId;
}

/// The present instant, in UTC.
pub trait Clock {
    fn now(&self) -> OffsetDateTime;
}

/// New opaque identifiers.
pub trait IdGenerator {
    fn new_id(&self) -> String;
}
