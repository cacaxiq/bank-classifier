//! The payments of a card whose purchases were never imported: they are in no
//! total, as every payment of a card, and nothing else would tell that spending
//! is missing. Calculated at every reading; nothing is matched for good.

use time::{Date, Duration};

use super::{CategorizedTransactionReader, SummaryFilter};
use crate::categorization::CardPaymentCategories;
use crate::ports::StoreFailure;
use crate::shared::{Money, Month, OwnerId};

/// The two sides of a payment are booked on different days: up to 13 apart in
/// the files seen (SP-011, Behavior 4).
const DAYS_APART: i64 = 15;

/// A credit card account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub account_id: String,
    pub account_name: String,
    /// Of the first and of the last movement; nothing when it has none.
    pub movement_dates: Option<(Date, Date)>,
}

/// A movement in a category of the payments of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPayment {
    pub account_id: String,
    pub is_on_card: bool,
    pub movement_date: Date,
    pub amount: Money,
}

/// The card that the payments are of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedCard {
    pub account_id: String,
    pub account_name: String,
    pub first_movement_date: Date,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlderCardPayments {
    /// Absent when nobody can tell of which card they are.
    pub card: Option<NamedCard>,
    pub transaction_count: u32,
    /// As a positive amount.
    pub total: Money,
}

/// Those of the current period and account (SP-019, Behavior 6). The
/// categories are told by Categorization: Reporting knows no rule.
pub(super) fn older_card_payments(
    transactions: &dyn CategorizedTransactionReader,
    categories: &dyn CardPaymentCategories,
    owner: &OwnerId,
    filter: &SummaryFilter,
) -> Result<Option<OlderCardPayments>, StoreFailure> {
    let cards = transactions.cards(owner)?;
    if cards.iter().all(|card| card.movement_dates.is_none()) {
        return Ok(None);
    }
    let payments =
        transactions.card_payments(owner, &categories.card_payment_categories(owner)?)?;
    Ok(OlderCardPayments::of(&cards, &payments, filter))
}

impl OlderCardPayments {
    /// Of `payments`, all of them whatever the filter, those that left a
    /// checking account, have no other side on any card and are old enough not
    /// to have it in a statement still to come. Nothing when there are none in
    /// the filter, or no card has movements.
    fn of(cards: &[Card], payments: &[CardPayment], filter: &SummaryFilter) -> Option<Self> {
        let dates = || cards.iter().filter_map(|card| card.movement_dates);
        let latest_first = dates().map(|(first, _)| first).max()?;
        let latest_last = dates().map(|(_, last)| last).max()?;
        let is_due = |payment: &&CardPayment| {
            let date = payment.movement_date;
            date < latest_first || latest_last - date >= Duration::days(DAYS_APART)
        };
        let missing: Vec<_> = without_other_side(payments)
            .into_iter()
            .filter(is_due)
            .collect();
        // One card, with movements, and nothing that it should have answered.
        let card = match cards {
            [card]
                if missing
                    .iter()
                    .all(|payment| payment.movement_date < latest_first) =>
            {
                Some(NamedCard {
                    account_id: card.account_id.clone(),
                    account_name: card.account_name.clone(),
                    first_movement_date: latest_first,
                })
            }
            _ => None,
        };

        let is_asked = |payment: &&CardPayment| {
            let month = Month::of(payment.movement_date);
            let is_of = |id: &str| {
                id == payment.account_id || cards.iter().any(|card| card.account_id == id)
            };
            filter.account_id.as_deref().is_none_or(is_of)
                && filter.from.is_none_or(|from| month >= Some(from))
                && filter.to.is_none_or(|to| month <= Some(to))
        };
        let asked: Vec<_> = missing.into_iter().filter(is_asked).collect();
        if asked.is_empty() {
            return None;
        }
        let total: i64 = asked.iter().map(|payment| -payment.amount.cents()).sum();
        Some(OlderCardPayments {
            card,
            transaction_count: u32::try_from(asked.len()).unwrap_or(u32::MAX),
            total: Money::from_cents(total),
        })
    }
}

/// The payments made from checking accounts that no movement of a card
/// answers. Each one there answers a single payment: the first one after it,
/// as the files seen have them, or else the last one before it.
fn without_other_side(payments: &[CardPayment]) -> Vec<&CardPayment> {
    let mut made: Vec<_> = payments
        .iter()
        .filter(|payment| !payment.is_on_card && payment.amount.cents() < 0)
        .collect();
    made.sort_by_key(|payment| payment.movement_date);
    let mut received: Vec<_> = payments
        .iter()
        .filter(|payment| payment.is_on_card && payment.amount.cents() > 0)
        .collect();
    received.sort_by_key(|payment| payment.movement_date);

    let apart = |made: &CardPayment, received: &CardPayment| -> Option<Duration> {
        (made.amount == received.amount.inverted())
            .then(|| made.movement_date - received.movement_date)
    };
    let days = Duration::days(DAYS_APART);
    received.retain(|received| {
        let after = made.iter().position(|made| {
            apart(made, received).is_some_and(|apart| (Duration::ZERO..=days).contains(&apart))
        });
        match after {
            Some(index) => {
                made.remove(index);
                false
            }
            None => true,
        }
    });
    for received in received {
        let before = made.iter().rposition(|made| {
            apart(made, received).is_some_and(|apart| (-days..Duration::ZERO).contains(&apart))
        });
        if let Some(index) = before {
            made.remove(index);
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use time::Month as CalendarMonth;

    use super::*;

    fn march(day: u8) -> Date {
        Date::from_calendar_date(2026, CalendarMonth::March, day).unwrap()
    }

    /// Days of March of the payments left, of `made` and `received`.
    fn left(made: &[(u8, i64)], received: &[(u8, i64)]) -> Vec<u8> {
        let payment = |is_on_card, (day, cents): &(u8, i64)| CardPayment {
            account_id: "a".into(),
            is_on_card,
            movement_date: march(*day),
            amount: Money::from_cents(*cents),
        };
        let payments: Vec<_> = made
            .iter()
            .map(|one| payment(false, one))
            .chain(received.iter().map(|one| payment(true, one)))
            .collect();
        without_other_side(&payments)
            .iter()
            .map(|payment| payment.movement_date.day())
            .collect()
    }

    #[test]
    fn a_payment_has_its_other_side_at_most_15_days_away() {
        for (made, received, expected) in [
            (&[(20, -5)][..], &[(20, 5)][..], &[][..]),
            (&[(20, -5)], &[(5, 5)], &[]),
            (&[(20, -5)], &[(4, 5)], &[20]),
            (&[(5, -5)], &[(20, 5)], &[]),
            (&[(4, -5)], &[(20, 5)], &[4]),
            (&[(20, -5)], &[(18, 6)], &[20]),
            // One answers one, the payment after it before the one before it.
            (&[(8, -5), (20, -5)], &[(10, 5)], &[8]),
            (&[(20, -5), (21, -5)], &[(10, 5)], &[21]),
            (&[(8, -5), (20, -5)], &[(10, 5), (11, 5)], &[]),
            // What comes back from a card is no payment.
            (&[(20, 5)], &[(20, -5)], &[]),
        ] {
            assert_eq!(left(made, received), expected, "{made:?} {received:?}");
        }
    }

    /// The days of March of the first and the last movement of each card.
    fn cards(days: &[Option<(u8, u8)>]) -> Vec<Card> {
        let card = |(position, days): (usize, &Option<(u8, u8)>)| Card {
            account_id: format!("card {position}"),
            account_name: format!("Card {position}"),
            movement_dates: days.map(|(first, last)| (march(first), march(last))),
        };
        days.iter().enumerate().map(card).collect()
    }

    // SP-019, Behavior 6
    #[test]
    fn sp019_which_payments_are_counted_and_when_the_card_is_named() {
        type Days = Option<(u8, u8)>;
        type Told = Option<(u32, bool)>;
        let one: &[Days] = &[Some((10, 31))];
        let two: &[Days] = &[Some((10, 31)), Some((5, 20))];
        let with_an_empty_one: &[Days] = &[Some((10, 31)), None];
        let cases: [(&[Days], &[u8], Told); 14] = [
            (&[], &[1], None),
            (&[None], &[1], None),
            (one, &[], None),
            (one, &[9], Some((1, true))),
            (one, &[1, 9], Some((2, true))),
            // From the first movement on, at least 15 days before the last.
            (one, &[10], Some((1, false))),
            (one, &[16], Some((1, false))),
            (one, &[17], None),
            // Too recent to count, so it brings no doubt.
            (one, &[9, 17], Some((1, true))),
            // Of a card that was never registered.
            (one, &[9, 16], Some((2, false))),
            (with_an_empty_one, &[9], Some((1, false))),
            (with_an_empty_one, &[17], None),
            // The latest first movement, and the latest last one.
            (two, &[9], Some((1, false))),
            (two, &[17], None),
        ];
        for (days, made, expected) in cases {
            let payments: Vec<_> = made.iter().map(|day| paid(*day)).collect();
            let everything = SummaryFilter::default();
            let told = OlderCardPayments::of(&cards(days), &payments, &everything);
            if let Some(told) = &told {
                assert_eq!(told.total.cents(), 5 * i64::from(told.transaction_count));
            }
            let told = told.map(|told| (told.transaction_count, told.card.is_some()));
            assert_eq!(told, expected, "{days:?} {made:?}");
        }
        // The card ends before the first movement of the other one.
        let apart = cards(&[Some((1, 2)), Some((20, 21))]);
        let told = OlderCardPayments::of(&apart, &[paid(19)], &SummaryFilter::default());
        assert_eq!(told.unwrap().transaction_count, 1);
    }

    #[test]
    fn sp019_the_doubt_about_the_card_does_not_depend_on_what_is_asked() {
        let payments = [paid(9), paid(16)];
        let filter = |account: &str| SummaryFilter {
            account_id: Some(account.into()),
            ..SummaryFilter::default()
        };
        let cards = cards(&[Some((10, 31))]);
        let count = |account: &str| {
            let told = OlderCardPayments::of(&cards, &payments, &filter(account))?;
            Some((told.transaction_count, told.card.is_some()))
        };
        assert_eq!(count("checking"), Some((2, false)));
        assert_eq!(count("card 0"), Some((2, false)));
        assert_eq!(count("savings"), None);
    }

    /// A payment made on this day of March.
    fn paid(day: u8) -> CardPayment {
        CardPayment {
            account_id: "checking".into(),
            is_on_card: false,
            movement_date: march(day),
            amount: Money::from_cents(-5),
        }
    }
}
