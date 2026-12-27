//! The months without some purchases because a card begins later (SP-020,
//! Behavior 4). Told in one place, because a card that took the place of
//! another leaves nothing out.

use time::Date;

use super::accounts_behind::{Account, DAYS_TO_PAY_A_BILL};
use super::card_payments::{is_due, CardPayment};
use crate::shared::Month;

/// A card that begins on this day, or later, left a week or more of the month
/// out.
const BEGINS_LATE: u8 = 8;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct BeforeCard {
    /// The latest first movement of a card.
    begins: Option<Date>,
    /// With several cards, the payments that none of them answers.
    payments: Option<Vec<Date>>,
}

impl BeforeCard {
    /// `unpaired` has the payments of a card without their other side. Only the
    /// cards with movements count.
    pub(super) fn of(cards: &[&Account], unpaired: &[&CardPayment]) -> Self {
        let begins: Vec<_> = cards
            .iter()
            .filter_map(|card| card.movement_dates.map(|(first, _)| first))
            .collect();
        let missing = || {
            let is_due = is_due(cards);
            let dates = unpaired.iter().map(|payment| payment.movement_date);
            dates.filter(is_due).collect()
        };
        BeforeCard {
            payments: (begins.len() > 1).then(missing),
            begins: begins.into_iter().max(),
        }
    }

    pub(super) fn is_in_doubt(&self, month: Month) -> bool {
        let Some((begins, first_month)) = self.begins.and_then(|day| Some((day, Month::of(day)?)))
        else {
            return false;
        };
        let is_before =
            month < first_month || (month == first_month && begins.day() >= BEGINS_LATE);
        // One card cannot tell what there was before it.
        let is_paid = self.payments.as_ref().is_none_or(|payments| {
            // Of purchases of the month, when it is paid in it or not long
            // after.
            payments.iter().any(|paid| {
                let earliest = Month::of(*paid - DAYS_TO_PAY_A_BILL);
                earliest <= Some(month) && Some(month) <= Month::of(*paid)
            })
        });
        is_before && is_paid
    }
}
