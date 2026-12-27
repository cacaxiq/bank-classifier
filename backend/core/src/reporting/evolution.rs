//! The figures month by month (SP-013).

use std::collections::BTreeMap;

use thiserror::Error;
use time::Date;

use super::accounts_behind::{what_may_be_missing, AccountBehind};
use super::card_payments::OlderCardPayments;
use super::summary::{share, CategoryTotal, Summary, SummaryFilter};
use super::CategorizedTransactionReader;
use crate::categorization::{CardPaymentCategories, CategoryKind};
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{Money, Month};

/// The months of a range that nobody chose.
const MONTHS_SHOWN: u32 = 12;
const MAX_MONTHS: u32 = 60;
/// With as many movements in a month, a checking account is in use every month.
const IN_USE: u32 = 5;

/// The figures of one month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolutionPoint {
    pub month: Month,
    pub income: Money,
    pub spending: Money,
    pub balance: Money,
    /// Of the category that is followed; absent when none is.
    pub category_total: Option<Money>,
    /// Against the point before; absent in the first one.
    pub category_change: Option<Money>,
    /// Of the change, in the size of the total before; absent when that is
    /// zero.
    pub category_change_basis_points: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evolution {
    /// Of the range and the account, internal transfers included.
    pub first_movement_date: Option<Date>,
    pub last_movement_date: Option<Date>,
    pub older_card_payments: Option<OlderCardPayments>,
    pub accounts_behind: Vec<AccountBehind>,
    /// Of the range, those without some purchases because a card begins later;
    /// the oldest first.
    pub months_before_card: Vec<Month>,
    /// Of the range, those in which no checking account moved, between two in
    /// use; the oldest first.
    pub months_without_checking: Vec<Month>,
    /// Every month of the range, the oldest first.
    pub points: Vec<EvolutionPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EvolutionError {
    #[error("the range ends before it begins, or has more than {MAX_MONTHS} months")]
    RangeInvalid,
    #[error("the owner has no such category of income or of spending")]
    CategoryNotFollowed,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

/// The figures of the current owner, month by month.
pub struct GetEvolution<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
    pub card_payment_categories: &'a dyn CardPaymentCategories,
}

impl GetEvolution<'_> {
    /// Of the range and the account of `asked`; of one category too, when it
    /// is given.
    pub fn run(
        &self,
        asked: &SummaryFilter,
        category_id: Option<&str>,
    ) -> Result<Evolution, EvolutionError> {
        let owner = self.current_owner.current_owner();
        if let Some(id) = category_id {
            let kind = self.transactions.category_kind(&owner, id)?;
            if !matches!(kind, Some(CategoryKind::Income | CategoryKind::Spending)) {
                return Err(EvolutionError::CategoryNotFollowed);
            }
        }
        let with_data = self
            .transactions
            .months(&owner, asked.account_id.as_deref())?;
        let Some((from, to)) = range(asked.from, asked.to, &with_data)? else {
            return Ok(Evolution::default());
        };
        let filter = SummaryFilter {
            account_id: asked.account_id.clone(),
            from: Some(from),
            to: Some(to),
        };
        let mut amounts: BTreeMap<Month, Vec<_>> = BTreeMap::new();
        for (month, amount) in self.transactions.amounts_by_month(&owner, &filter)? {
            amounts.entry(month).or_default().push(amount);
        }
        let dates = || amounts.values().flatten();
        let first_movement_date = dates().map(|amount| amount.first_date).min();
        let last_movement_date = dates().map(|amount| amount.last_date).max();
        // The same calculation as the report of each month.
        let summaries: Vec<_> = std::iter::successors(Some(from), |month| month.next())
            .take_while(|month| *month <= to)
            .map(|month| {
                let of_month = amounts.get(&month).map_or(&[][..], Vec::as_slice);
                (month, Summary::of(of_month))
            })
            .collect();
        // One account says what it has by its own months.
        let checking = match filter.account_id {
            Some(_) => BTreeMap::new(),
            None => self.transactions.checking_movements(&owner)?,
        };
        let categories = self.card_payment_categories;
        let missing = what_may_be_missing(self.transactions, categories, &owner, &filter)?;
        Ok(Evolution {
            first_movement_date,
            last_movement_date,
            older_card_payments: missing.older_card_payments,
            accounts_behind: missing.accounts_behind,
            months_before_card: summaries
                .iter()
                .map(|(month, _)| *month)
                .filter(|month| missing.before_card.is_in_doubt(*month))
                .collect(),
            months_without_checking: summaries
                .iter()
                .map(|(month, _)| *month)
                .filter(|month| is_missing_between(&checking, *month))
                .collect(),
            points: points(&summaries, category_id),
        })
    }
}

/// Whether nothing moved in a month and the nearest ones that have movements,
/// before and after it, have enough of them. So a savings account that moves
/// each quarter lacks nothing. `movements` has only the months with any,
/// whatever the range that is shown.
fn is_missing_between(movements: &BTreeMap<Month, u32>, month: Month) -> bool {
    let is_in_use = |nearest: Option<(&Month, &u32)>| nearest.is_some_and(|(_, n)| *n >= IN_USE);
    !movements.contains_key(&month)
        && is_in_use(movements.range(..month).next_back())
        && is_in_use(movements.range(month..).next())
}

/// The first and the last month to show. `with_data` has the months with data,
/// the newest first. Nothing when there are none and no range was asked. An
/// end that nobody asked for never puts the range upside down: a range asked
/// outside the data is shown with its months at zero.
fn range(
    from: Option<Month>,
    to: Option<Month>,
    with_data: &[Month],
) -> Result<Option<(Month, Month)>, EvolutionError> {
    let (newest, oldest) = (with_data.first().copied(), with_data.last().copied());
    let last = match (from, to) {
        (_, Some(to)) => to,
        (Some(from), None) => newest.map_or(from, |newest| newest.max(from)),
        (None, None) => match newest {
            Some(newest) => newest,
            None => return Ok(None),
        },
    };
    let first = from.unwrap_or_else(|| {
        let first = last.months_before(MONTHS_SHOWN - 1);
        oldest.map_or(first, |oldest| first.max(oldest).min(last))
    });
    if !(1..=MAX_MONTHS).contains(&first.months_to(last)) {
        return Err(EvolutionError::RangeInvalid);
    }
    Ok(Some((first, last)))
}

/// One for each summary, in the same order; each category total is compared
/// with the one before.
fn points(summaries: &[(Month, Summary)], category_id: Option<&str>) -> Vec<EvolutionPoint> {
    let mut before: Option<Money> = None;
    summaries
        .iter()
        .map(|(month, summary)| {
            let total = category_id.map(|id| category_total(summary, id));
            let change = total
                .zip(before)
                .map(|(total, before)| Money::from_cents(total.cents() - before.cents()));
            // In the size of the total before, so that more is always positive.
            let in_basis_points = change
                .zip(before)
                .and_then(|(change, before)| share(change.cents(), before.cents().abs()));
            before = total;
            EvolutionPoint {
                month: *month,
                income: summary.income,
                spending: summary.spending,
                balance: summary.balance,
                category_total: total,
                category_change: change,
                category_change_basis_points: in_basis_points,
            }
        })
        .collect()
}

/// In the sense of the kind of the category; zero in a month without it.
fn category_total(summary: &Summary, category_id: &str) -> Money {
    let is_it = |line: &&CategoryTotal| line.category_id == category_id;
    let mut lines = summary
        .income_by_category
        .iter()
        .chain(&summary.spending_by_category);
    lines
        .find(is_it)
        .map_or(Money::from_cents(0), |line| line.total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reporting::CategoryAmount;

    fn month(text: &str) -> Month {
        text.parse().unwrap()
    }

    /// The range for the ends asked and the months with data, the newest first.
    fn shown(from: &str, to: &str, with_data: &[&str]) -> Result<Option<String>, EvolutionError> {
        let asked = |text: &str| (!text.is_empty()).then(|| month(text));
        let with_data: Vec<_> = with_data.iter().map(|text| month(text)).collect();
        let found = range(asked(from), asked(to), &with_data)?;
        Ok(found.map(|(first, last)| format!("{first} {last}")))
    }

    // SP-013, Behavior 1
    #[test]
    fn sp013_the_range_in_each_case() {
        for (from, to, with_data, expected) in [
            // More than twelve months, exactly twelve, fewer and with a gap, one.
            ("", "", &["2026-03", "2025-01"][..], "2025-04 2026-03"),
            ("", "", &["2026-03", "2025-04"], "2025-04 2026-03"),
            ("", "", &["2026-02", "2025-11"], "2025-11 2026-02"),
            ("", "", &["2026-02"], "2026-02 2026-02"),
            // Only one end.
            ("", "2026-01", &["2026-03", "2024-01"], "2025-02 2026-01"),
            ("", "2026-01", &["2026-03", "2025-10"], "2025-10 2026-01"),
            ("2024-06", "", &["2026-03", "2024-01"], "2024-06 2026-03"),
            ("2023-06", "", &["2026-03", "2024-01"], "2023-06 2026-03"),
            // Only one end, outside the data.
            ("", "2023-01", &["2026-03", "2024-01"], "2023-01 2023-01"),
            ("2026-05", "", &["2026-03", "2024-01"], "2026-05 2026-05"),
            // Both, whatever the data.
            ("2020-01", "2020-02", &["2026-03"], "2020-01 2020-02"),
            ("2020-01", "2024-12", &["2026-03"], "2020-01 2024-12"),
            // Without data.
            ("2026-01", "2026-02", &[], "2026-01 2026-02"),
            ("2026-01", "", &[], "2026-01 2026-01"),
            ("", "2026-01", &[], "2025-02 2026-01"),
        ] {
            let found = shown(from, to, with_data);
            let expected = Ok(Some(expected.to_string()));
            assert_eq!(found, expected, "{from:?} {to:?} {with_data:?}");
        }
        assert_eq!(shown("", "", &[]), Ok(None));
        for (from, to) in [
            ("2026-02", "2026-01"),
            ("2020-01", "2025-01"),
            ("2021-03", ""),
        ] {
            let found = shown(from, to, &["2026-03"]);
            assert_eq!(found, Err(EvolutionError::RangeInvalid), "{from} {to}");
        }
    }

    // SP-021/TC-5, Behavior 3
    #[test]
    fn sp021_a_month_without_movements_between_two_in_use() {
        for (movements, expected) in [
            (&[("2026-04", 5), ("2026-06", 5)][..], &["2026-05"][..]),
            (&[("2026-04", 4), ("2026-06", 5)], &[]),
            (&[("2026-04", 5), ("2026-06", 4)], &[]),
            // A gap of three months, at the turn of the year.
            (
                &[("2025-11", 9), ("2026-03", 5)],
                &["2025-12", "2026-01", "2026-02"],
            ),
            // The nearest one decides, not one further away.
            (&[("2026-03", 50), ("2026-04", 1), ("2026-06", 9)], &[]),
            (&[("2026-04", 9), ("2026-05", 1), ("2026-06", 9)], &[]),
            // Nothing on one side.
            (&[("2026-04", 9)], &[]),
            (&[], &[]),
        ] {
            let counts = movements.iter().map(|(at, count)| (month(at), *count));
            let counts = counts.collect();
            let year = std::iter::successors(Some(month("2025-10")), |month| month.next());
            let told: Vec<_> = year
                .take(12)
                .filter(|month| is_missing_between(&counts, *month))
                .map(|month| month.to_string())
                .collect();
            assert_eq!(told, expected, "{movements:?}");
        }
    }

    // SP-013, Behavior 1
    #[test]
    fn sp013_the_change_of_a_category_from_each_total() {
        let of_month = |cents: Option<i64>| {
            let date = Date::from_calendar_date(2026, time::Month::March, 5).unwrap();
            let amount = cents.map(|cents| CategoryAmount {
                category_id: "c".into(),
                category_name: "C".into(),
                kind: CategoryKind::Spending,
                fixed_commitment: false,
                direction: Money::from_cents(-cents).direction(),
                transaction_count: 1,
                sum: Money::from_cents(-cents),
                first_date: date,
                last_date: date,
            });
            Summary::of(amount.as_slice())
        };
        for (before, after, change, share) in [
            (Some(1_000), Some(1_100), 100, Some(1_000)),
            (Some(1_000), Some(970), -30, Some(-300)),
            (Some(300), Some(400), 100, Some(3_333)),
            // More refunds than spending before: more is still positive.
            (Some(-200), Some(100), 300, Some(15_000)),
            (Some(-200), Some(-300), -100, Some(-5_000)),
            (Some(500), None, -500, Some(-10_000)),
            (None, Some(500), 500, None),
            (Some(0), Some(500), 500, None),
            (None, None, 0, None),
        ] {
            let summaries = [
                (month("2026-02"), of_month(before)),
                (month("2026-03"), of_month(after)),
            ];
            let points = points(&summaries, Some("c"));
            assert_eq!(
                points[0].category_total,
                before.or(Some(0)).map(Money::from_cents)
            );
            assert_eq!(points[0].category_change, None);
            assert_eq!(points[0].category_change_basis_points, None);
            let told = points[1].category_change.map(Money::cents);
            assert_eq!(told, Some(change), "{before:?} {after:?}");
            let told = points[1].category_change_basis_points;
            assert_eq!(told, share, "{before:?} {after:?}");
        }
        let nobody = super::points(&[(month("2026-02"), of_month(Some(1)))], None);
        assert_eq!(nobody[0].category_total, None);
        assert_eq!(nobody[0].spending.cents(), 1);
    }
}
