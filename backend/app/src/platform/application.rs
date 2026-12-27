//! What the use cases get from the outside, put together once at start-up.

use bank_classifier_core::categorization::AssignCategories;
use bank_classifier_core::events::{EventPublisher, TransactionsImported};
use bank_classifier_core::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use bank_classifier_core::shared::OwnerId;
use time::{Date, Month, OffsetDateTime, Time};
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
            rules: self.unit,
            transactions: self.unit,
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

    /// Rewrites the store after a use case that asked for it.
    pub async fn rewrite_store(&self) -> Result<(), StoreFailure> {
        let store = self.store.clone();
        blocking(move || store.rewrite()).await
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

/// Reads what `date_text` writes.
pub fn date_of(text: &str) -> Option<Date> {
    let mut parts = text.splitn(3, '-');
    let mut next = || parts.next()?.parse::<u16>().ok();
    let (year, month, day) = (next()?, next()?, next()?);
    let month = Month::try_from(u8::try_from(month).ok()?).ok()?;
    Date::from_calendar_date(i32::from(year), month, u8::try_from(day).ok()?).ok()
}

/// Reads what `instant_text` writes.
pub fn instant_of(text: &str) -> Option<OffsetDateTime> {
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let mut parts = time.splitn(3, ':');
    let mut next = || parts.next()?.parse::<u8>().ok();
    let time = Time::from_hms(next()?, next()?, next()?).ok()?;
    Some(date_of(date)?.with_time(time).assume_utc())
}

#[cfg(test)]
mod tests {
    use super::super::store::failure;
    use super::*;

    #[test]
    fn an_instant_is_stored_in_utc() {
        let instant = OffsetDateTime::from_unix_timestamp(1_772_668_800).unwrap();
        assert_eq!(instant_text(instant), "2026-03-05T00:00:00Z");
        let elsewhere = instant.to_offset(time::UtcOffset::from_hms(5, 30, 0).unwrap());
        assert_eq!(instant_text(elsewhere), "2026-03-05T00:00:00Z");
    }

    #[test]
    fn dates_and_instants_are_read_as_they_are_written() {
        let instant = OffsetDateTime::from_unix_timestamp(1_772_672_461).unwrap();
        assert_eq!(instant_of(&instant_text(instant)), Some(instant));
        assert_eq!(date_of(&date_text(instant.date())), Some(instant.date()));
        for text in ["", "2026-03", "2026-02-30", "2026-13-01", "2026-03-05-1"] {
            assert_eq!(date_of(text), None, "{text:?}");
        }
        for text in [
            "",
            "2026-03-05",
            "2026-03-05T00:00:00",
            "2026-03-05T24:00:00Z",
        ] {
            assert_eq!(instant_of(text), None, "{text:?}");
        }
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

    // SP-004, Behavior 2: handling the event again changes nothing, and what
    // the person decided stays.
    #[test]
    fn an_event_handled_again_gives_the_same_assignments() {
        let folder = tempfile::tempdir().unwrap();
        let handled = |store: &Store| {
            store.unit_of_work(|unit| {
                unit.connection()
                    .execute_batch(&format!(
                        "INSERT INTO accounts
                             VALUES ('a', '{LOCAL_OWNER_ID}', 'A', 'a', 'checking', 'now');
                         INSERT INTO imports
                             VALUES ('i', '{LOCAL_OWNER_ID}', 'a', 'a.csv', 'now', 2, 0, 0);
                         INSERT INTO transactions VALUES
                             ('t1', '{LOCAL_OWNER_ID}', 'a', 'i', 1, '2026-03-05',
                              'LIDL', 'lidl', -1),
                             ('t2', '{LOCAL_OWNER_ID}', 'a', 'i', 2, '2026-03-05',
                              'LIDL', 'lidl', -1);"
                    ))
                    .map_err(failure)?;
                let assignments = || -> Vec<(String, String, Option<String>)> {
                    unit.connection()
                        .prepare(
                            "SELECT category_id, source, rule_id FROM category_assignments
                             ORDER BY transaction_id",
                        )
                        .unwrap()
                        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                        .unwrap()
                        .collect::<Result<_, _>>()
                        .unwrap()
                };
                let event = TransactionsImported {
                    owner: LocalOwner.current_owner(),
                    account_id: "a".into(),
                    import_id: "i".into(),
                    transaction_ids: vec!["t1".into(), "t2".into()],
                    occurred_at: SystemClock.now(),
                };
                Subscribers { unit }.publish(&event)?;
                let first = assignments();
                assert!(first.len() == 2 && first.iter().all(|one| one.1 == "rule"));
                unit.connection()
                    .execute_batch(
                        "UPDATE category_assignments SET source = 'manual', rule_id = NULL
                         WHERE transaction_id = 't1'",
                    )
                    .map_err(failure)?;
                Subscribers { unit }.publish(&event)?;
                let second = assignments();
                assert_eq!(second[0].1, "manual");
                assert_eq!(second[1], first[1]);
                Ok::<_, StoreFailure>(())
            })
        };
        crate::testing::start_with(folder.path(), |store| {
            handled(store).unwrap();
            axum::Router::new()
        });
    }
}
