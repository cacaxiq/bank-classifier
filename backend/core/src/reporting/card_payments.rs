//! The payments of a card whose purchases were never imported: they are in no
//! total, as every payment of a card, and nothing else would tell that spending
//! is missing. Calculated at every reading; nothing is matched for good.

use time::{Date, Duration};

use super::SummaryFilter;
use crate::shared::{Money, Month};

/// The two sides of a payment are booked on different days: up to 13 apart in
/// the files seen (SP-011, Behavior 4).
const DAYS_APART: i64 = 15;

/// A credit card account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub account_id: String,
    pub account_name: String,
    pub first_movement_date: Option<Date>,
}

/// A movement in the category of the payments of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPayment {
    pub account_id: String,
    pub is_on_card: bool,
    pub movement_date: Date,
    pub amount: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlderCardPayments {
    pub card_account_id: String,
    pub card_account_name: String,
    pub card_first_movement_date: Date,
    pub transaction_count: u32,
    /// As a positive amount.
    pub total: Money,
}

/// The card, when there is no doubt which one a payment is of: the only one.
/// One without movements counts too, because its payments could be there.
pub(super) fn only_card(cards: &[Card]) -> Option<(&Card, Date)> {
    match cards {
        [card] => Some((card, card.first_movement_date?)),
        _ => None,
    }
}

impl OlderCardPayments {
    /// Of `payments`, all of them whatever the filter, those that left a
    /// checking account before the first movement of the card and have no other
    /// side on it. Nothing when there are none in the filter.
    pub(super) fn of(
        card: &Card,
        first: Date,
        payments: &[CardPayment],
        filter: &SummaryFilter,
    ) -> Option<Self> {
        let is_asked = |payment: &CardPayment| {
            let month = Month::of(payment.movement_date);
            let account = filter.account_id.as_deref();
            account.is_none_or(|id| id == payment.account_id || id == card.account_id)
                && filter.from.is_none_or(|from| month >= Some(from))
                && filter.to.is_none_or(|to| month <= Some(to))
        };
        let older: Vec<_> = without_other_side(payments)
            .into_iter()
            .filter(|payment| payment.movement_date < first && is_asked(payment))
            .collect();
        if older.is_empty() {
            return None;
        }
        let total: i64 = older.iter().map(|payment| -payment.amount.cents()).sum();
        Some(OlderCardPayments {
            card_account_id: card.account_id.clone(),
            card_account_name: card.account_name.clone(),
            card_first_movement_date: first,
            transaction_count: u32::try_from(older.len()).unwrap_or(u32::MAX),
            total: Money::from_cents(total),
        })
    }
}

/// The payments made from checking accounts that no movement of the card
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

    #[test]
    fn only_one_card_with_movements_is_sure() {
        let card = |first_movement_date| Card {
            account_id: "c".into(),
            account_name: "C".into(),
            first_movement_date,
        };
        assert!(only_card(&[]).is_none());
        assert!(only_card(&[card(None)]).is_none());
        assert!(only_card(&[card(Some(march(1)))]).is_some());
        assert!(only_card(&[card(Some(march(1))), card(None)]).is_none());
    }
}
