//! The payments of a card whose purchases were never imported: they are in no
//! total, as every payment of a card, and nothing else would tell that spending
//! is missing. Calculated at every reading; nothing is matched for good.

use time::{Date, Duration};

use super::accounts_behind::Account;
use super::SummaryFilter;
use crate::categorization::CardPaymentCategory;
use crate::shared::{Money, Month};

/// The two sides of a payment are booked on different days: up to 13 apart in
/// the files seen (SP-011, Behavior 4).
pub(super) const DAYS_APART: Duration = Duration::days(15);

/// One side of a payment of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPayment {
    pub account_id: String,
    pub is_on_card: bool,
    pub movement_date: Date,
    pub amount: Money,
}

/// A movement in a category that has payments of a card.
#[derive(Clone, PartialEq, Eq)]
pub struct TransferFound {
    pub category_id: String,
    pub description: String,
    /// What it is, if it is one.
    pub payment: CardPayment,
}

/// Those that are payments of a card. What is on a card can only answer one
/// that left a checking account, never ask for an answer, so there it is taken
/// whatever it says.
pub(super) fn payments_among(
    found: Vec<TransferFound>,
    categories: &[CardPaymentCategory],
) -> Vec<CardPayment> {
    let is_payment = |one: &TransferFound| {
        let mut categories = categories.iter();
        let category = categories.find(|category| category.category_id == one.category_id);
        one.payment.is_on_card || category.is_some_and(|it| it.is_payment(&one.description))
    };
    let payments = found.into_iter().filter(is_payment);
    payments.map(|one| one.payment).collect()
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

impl OlderCardPayments {
    /// Those of the current period and account (SP-019, Behavior 6). `unpaired`
    /// has the payments `without_other_side`, all of them whatever the filter;
    /// told are the ones old enough not to have it in a statement still to
    /// come. Nothing when there are none in the filter, or no card has
    /// movements.
    pub(super) fn of(
        cards: &[&Account],
        unpaired: &[&CardPayment],
        filter: &SummaryFilter,
    ) -> Option<Self> {
        let dates = || cards.iter().filter_map(|card| card.movement_dates);
        let latest_first = dates().map(|(first, _)| first).max()?;
        let is_due = is_due(cards);
        let missing: Vec<_> = unpaired
            .iter()
            .filter(|payment| is_due(&payment.movement_date))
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

        let is_asked = |payment: &&&CardPayment| {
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

/// Whether the other side of a payment of this day should already be here, and
/// is not in a statement still to come.
pub(super) fn is_due(cards: &[&Account]) -> impl Fn(&Date) -> bool {
    let dates = || cards.iter().filter_map(|card| card.movement_dates);
    let latest_first = dates().map(|(first, _)| first).max();
    let latest_last = dates().map(|(_, last)| last).max();
    move |date| {
        latest_first.is_some_and(|first| *date < first)
            || latest_last.is_some_and(|last| last - *date >= DAYS_APART)
    }
}

/// The payments made from checking accounts that no movement of a card
/// answers. Each one there answers a single payment: the first one after it,
/// as the files seen have them, or else the last one before it.
pub(super) fn without_other_side(payments: &[CardPayment]) -> Vec<&CardPayment> {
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
    received.retain(|received| {
        let after = made.iter().position(|made| {
            apart(made, received)
                .is_some_and(|apart| (Duration::ZERO..=DAYS_APART).contains(&apart))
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
            apart(made, received)
                .is_some_and(|apart| (-DAYS_APART..Duration::ZERO).contains(&apart))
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
    use crate::importing::AccountType;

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

    // SP-021, Behavior 2
    #[test]
    fn sp021_the_texts_limit_only_what_leaves_a_checking_account() {
        let category = |id: &str, texts: Option<&[&str]>| CardPaymentCategory {
            category_id: id.into(),
            texts: texts.map(|texts| texts.iter().map(|text| text.to_string()).collect()),
        };
        let categories = [
            category("bills", None),
            category("mixed", Some(&["pagamento cartao", "no cartao"])),
        ];
        for (category_id, description, on_checking) in [
            ("bills", "TRF POUPANCA", true),
            ("mixed", "VIS Pagamento  Cartão 7", true),
            ("mixed", "PAGO NO CARTÃO", true),
            ("mixed", "TRF POUPANCA", false),
            ("mixed", "PAGAMENTO", false),
            ("another", "PAGAMENTO CARTAO", false),
        ] {
            for is_on_card in [false, true] {
                let found = TransferFound {
                    category_id: category_id.into(),
                    description: description.into(),
                    payment: CardPayment {
                        is_on_card,
                        ..paid(9)
                    },
                };
                let is_taken = !payments_among(vec![found], &categories).is_empty();
                assert_eq!(is_taken, is_on_card || on_checking, "{description}");
            }
        }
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
    fn cards(days: &[Option<(u8, u8)>]) -> Vec<Account> {
        let card = |(position, days): (usize, &Option<(u8, u8)>)| Account {
            account_id: format!("card {position}"),
            account_name: format!("Card {position}"),
            account_type: AccountType::CreditCard,
            movement_dates: days.map(|(first, last)| (march(first), march(last))),
            last_imported_on: None,
        };
        days.iter().enumerate().map(card).collect()
    }

    fn told(
        cards: &[Account],
        payments: &[CardPayment],
        filter: &SummaryFilter,
    ) -> Option<OlderCardPayments> {
        let cards: Vec<_> = cards.iter().collect();
        OlderCardPayments::of(&cards, &without_other_side(payments), filter)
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
            let found = told(&cards(days), &payments, &everything);
            if let Some(found) = &found {
                assert_eq!(found.total.cents(), 5 * i64::from(found.transaction_count));
            }
            let found = found.map(|found| (found.transaction_count, found.card.is_some()));
            assert_eq!(found, expected, "{days:?} {made:?}");
        }
        // The card ends before the first movement of the other one.
        let apart = cards(&[Some((1, 2)), Some((20, 21))]);
        let found = told(&apart, &[paid(19)], &SummaryFilter::default());
        assert_eq!(found.unwrap().transaction_count, 1);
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
            let found = told(&cards, &payments, &filter(account))?;
            Some((found.transaction_count, found.card.is_some()))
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
