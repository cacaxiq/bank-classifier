//! What the use cases get from the outside, put together once at start-up.

use bank_classifier_core::categorization::AssignCategories;
use bank_classifier_core::events::{EventPublisher, TransactionsImported};
use bank_classifier_core::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use bank_classifier_core::shared::OwnerId;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::settings::StatementLimits;
use super::store::{Store, UnitOfWork};

/// The one owner of the MVP. Publication replaces `LocalOwner` with the
/// signed-in person (ADR 0004).
const LOCAL_OWNER_ID: &str = "00000000-0000-4000-8000-000000000001";

#[derive(Debug, Clone, Copy)]
pub struct LocalOwner;

impl CurrentOwner for LocalOwner {
    fn current_owner(&self) -> OwnerId {
        OwnerId::new(LOCAL_OWNER_ID)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RandomIds;

impl IdGenerator for RandomIds {
    fn new_id(&self) -> String {
        Uuid::new_v4().to_string()
    }
}

/// Hands the events of a use case to the contexts that consume them, inside
/// the unit of work of that use case.
pub struct Subscribers<'a> {
    pub unit: &'a UnitOfWork<'a>,
}

impl EventPublisher for Subscribers<'_> {
    fn publish(&self, event: &TransactionsImported) -> Result<(), StoreFailure> {
        AssignCategories {
            categories: self.unit,
            assignments: self.unit,
        }
        .handle(event)
    }
}

/// Shared by every request.
#[derive(Clone)]
pub struct Application {
    pub store: Store,
    pub current_owner: LocalOwner,
    pub clock: SystemClock,
    pub ids: RandomIds,
    pub statement_limits: StatementLimits,
}

impl Application {
    pub fn new(store: Store, statement_limits: StatementLimits) -> Self {
        Application {
            store,
            current_owner: LocalOwner,
            clock: SystemClock,
            ids: RandomIds,
            statement_limits,
        }
    }

    /// Runs a use case in one unit of work, on a thread where it may block.
    /// A panic in it goes on in the request, which answers it.
    pub async fn run<T, E>(
        &self,
        use_case: impl FnOnce(&Application, &UnitOfWork<'_>) -> Result<T, E> + Send + 'static,
    ) -> Result<T, E>
    where
        T: Send + 'static,
        E: From<StoreFailure> + Send + 'static,
    {
        let application = self.clone();
        blocking(move || {
            application
                .store
                .unit_of_work(|unit| use_case(&application, unit))
        })
        .await
    }

    /// Whether the store answers.
    pub async fn check_store(&self) -> Result<(), StoreFailure> {
        let store = self.store.clone();
        blocking(move || store.check()).await
    }
}

/// Runs `work`, which reads a file nobody has checked, on a thread where it
/// may block. A panic in it stays there: `None`.
pub async fn contained<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    tokio::task::spawn_blocking(work).await.ok()
}

async fn blocking<T, E>(work: impl FnOnce() -> Result<T, E> + Send + 'static) -> Result<T, E>
where
    T: Send + 'static,
    E: From<StoreFailure> + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(result) => result,
        Err(error) => match error.try_into_panic() {
            Ok(panic) => std::panic::resume_unwind(panic),
            // The runtime is shutting down and did not start the work.
            Err(_) => Err(StoreFailure::Unavailable.into()),
        },
    }
}

/// A date as it is stored and sent: ISO 8601.
pub fn date_text(date: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

/// An instant as it is stored and sent: UTC, ISO 8601, whole seconds.
pub fn instant_text(instant: OffsetDateTime) -> String {
    let utc = instant.to_offset(time::UtcOffset::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        date_text(utc.date()),
        utc.hour(),
        utc.minute(),
        utc.second()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instant_is_stored_in_utc() {
        let instant = OffsetDateTime::from_unix_timestamp(1_772_668_800).unwrap();
        assert_eq!(instant_text(instant), "2026-03-05T00:00:00Z");
        let elsewhere = instant.to_offset(time::UtcOffset::from_hms(5, 30, 0).unwrap());
        assert_eq!(instant_text(elsewhere), "2026-03-05T00:00:00Z");
    }

    #[tokio::test]
    async fn a_reader_that_panics_is_contained() {
        assert_eq!(contained(|| 1).await, Some(1));
        let panics = || -> u32 { panic!("a provoked panic") };
        assert_eq!(contained(panics).await, None);
    }

    #[test]
    fn identifiers_are_uuids_and_differ() {
        let (first, second) = (RandomIds.new_id(), RandomIds.new_id());
        assert!(Uuid::parse_str(&first).is_ok());
        assert_ne!(first, second);
    }
}
