//! The accounts whose statement ends before that of the others, so that the
//! last months look complete and are not (SP-020, SP-021, ADR 0020). Told from the
//! movements at every reading: nobody declares that an account is closed.

use time::{Date, Duration};

use super::before_card::BeforeCard;
use super::card_payments::{
    is_due, payments_among, without_other_side, CardPayment, OlderCardPayments, DAYS_APART,
};
use super::{CategorizedTransactionReader, SummaryFilter};
use crate::categorization::CardPaymentCategories;
use crate::importing::AccountType;
use crate::ports::StoreFailure;
use crate::shared::{Month, OwnerId};

/// Without movements for this long while the others have them, an account
/// stopped. As many days missing from a month put it in doubt.
const DAYS_STOPPED: Duration = Duration::days(7);
/// For less than this, an account that stopped is still taken as used.
const DAYS_STILL_USED: Duration = Duration::days(90);
/// A bill comes up to 31 days after a purchase and is paid some 20 days later,
/// so one paid later than this is of purchases that are not here.
pub(super) const DAYS_TO_PAY_A_BILL: Duration = Duration::days(50);
/// A statement brought as late as those of the others lacks nothing, up to
/// this long without movements: longer than a month, it can be an old file.
/// Unless a bill proves the opposite.
const DAYS_WITHOUT_MOVEMENTS: Duration = Duration::days(35);
/// A card that took the place of another begins at most this long before or
/// after its last movement. Two in use together begin far from it.
const DAYS_TO_REPLACE: Duration = Duration::days(35);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub account_id: String,
    pub account_name: String,
    pub account_type: AccountType,
    /// Of the first and of the last movement; nothing when it has none.
    pub movement_dates: Option<(Date, Date)>,
    /// The day of its latest import, also of one that added nothing. In UTC.
    pub last_imported_on: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountBehind {
    pub account_id: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub last_movement_date: Date,
    /// The first month that may be incomplete; so may every later one.
    pub in_doubt_from: Month,
    /// Of the latest bill that proves that the statement of a card is old.
    pub unmatched_payment_date: Option<Date>,
}

/// What makes the figures of some months less than they were.
pub(super) struct Missing {
    pub older_card_payments: Option<OlderCardPayments>,
    pub accounts_behind: Vec<AccountBehind>,
    pub before_card: BeforeCard,
}

/// All of it from one reading. The categories of the payments of a card are
/// told by Categorization: Reporting knows no rule.
pub(super) fn what_may_be_missing(
    transactions: &dyn CategorizedTransactionReader,
    categories: &dyn CardPaymentCategories,
    owner: &OwnerId,
    filter: &SummaryFilter,
) -> Result<Missing, StoreFailure> {
    let accounts = transactions.accounts(owner)?;
    let cards: Vec<_> = accounts
        .iter()
        .filter(|account| account.account_type == AccountType::CreditCard)
        .collect();
    // Without a movement on a card, its payments tell nothing.
    let payments = if cards.iter().any(|card| card.movement_dates.is_some()) {
        let categories = categories.card_payment_categories(owner)?;
        let ids: Vec<_> = categories.iter().map(|one| &*one.category_id).collect();
        payments_among(transactions.transfers_in(owner, &ids)?, &categories)
    } else {
        Vec::new()
    };
    let unpaired = without_other_side(&payments);
    let older_card_payments = OlderCardPayments::of(&cards, &unpaired, filter);
    // The ends of one account are told by its own dates.
    let (accounts_behind, before_card) = match filter.account_id {
        Some(_) => (Vec::new(), BeforeCard::default()),
        None => (
            accounts_behind(&accounts, &unpaired, filter.to),
            BeforeCard::of(&cards, &unpaired),
        ),
    };
    Ok(Missing {
        older_card_payments,
        accounts_behind,
        before_card,
    })
}

/// Those with a month in doubt up to `to`, the first in doubt first. `unpaired`
/// has the payments of a card without their other side, whatever the period.
fn accounts_behind(
    accounts: &[Account],
    unpaired: &[&CardPayment],
    to: Option<Month>,
) -> Vec<AccountBehind> {
    let last_of = |account: &Account| account.movement_dates.map(|(_, last)| last);
    let is_checking = |account: &Account| account.account_type == AccountType::Checking;
    let checking_accounts = accounts
        .iter()
        .filter(|account| is_checking(account) && account.movement_dates.is_some())
        .count();
    let cards: Vec<_> = accounts.iter().filter(|one| !is_checking(one)).collect();
    let last_due_payment = {
        let dates = unpaired.iter().map(|payment| payment.movement_date);
        dates.filter(is_due(&cards)).max()
    };
    // A payment after the last movement can be of the card that stopped.
    let is_replaced = |last: Date| {
        last_due_payment.is_none_or(|paid| paid <= last)
            && cards.iter().any(|other| {
                other.movement_dates.is_some_and(|(first, end)| {
                    end > last && (first - last).abs() <= DAYS_TO_REPLACE
                })
            })
    };
    // By then the other side of a payment made after the card stopped would be
    // in a complete statement. It cannot be given to one of several cards.
    let checking_end = {
        let checking = accounts.iter().filter(|account| is_checking(account));
        checking.filter_map(last_of).max()
    };
    let proof_after = |last: Date| {
        let dates = unpaired.iter().map(|payment| payment.movement_date);
        dates
            .filter(|paid| *paid > last)
            .filter(|paid| checking_end.is_some_and(|end| end - *paid >= DAYS_APART))
            .max()
    };
    let last_payment = unpaired.iter().map(|payment| payment.movement_date).max();

    let mut behind: Vec<_> = accounts
        .iter()
        .filter_map(|account| {
            let last = last_of(account)?;
            // A card is seen from the checking accounts, which pay it.
            let days_after = |other: &Account| last_of(other).map(|other| other - last);
            let ahead: Vec<_> = accounts
                .iter()
                .filter(|other| match account.account_type {
                    AccountType::CreditCard => is_checking(other),
                    AccountType::Checking => other.account_id != account.account_id,
                })
                .filter(|other| days_after(other) >= Some(DAYS_STOPPED))
                .collect();
            // Nothing when none is: the account did not stop.
            let apart = ahead.iter().filter_map(|other| days_after(other)).max()?;
            let newest_import = ahead.iter().map(|other| other.last_imported_on).max()?;
            // What was not there yet, or it would have come with the import.
            let is_as_new = account.last_imported_on >= newest_import;
            let proof = match account.account_type {
                AccountType::CreditCard => proof_after(last),
                AccountType::Checking => None,
            };
            if is_as_new && apart <= DAYS_WITHOUT_MOVEMENTS && proof.is_none() {
                return None;
            }
            let is_used_by_other_signs = match account.account_type {
                AccountType::CreditCard => {
                    last_payment.is_some_and(|paid| paid - last > DAYS_TO_PAY_A_BILL)
                }
                AccountType::Checking => checking_accounts == 1,
            };
            let is_used = apart < DAYS_STILL_USED || is_used_by_other_signs;
            if !is_used || (!is_checking(account) && is_replaced(last)) {
                return None;
            }
            let in_doubt_from = in_doubt_from(last)?;
            to.is_none_or(|to| in_doubt_from <= to)
                .then(|| AccountBehind {
                    account_id: account.account_id.clone(),
                    account_name: account.account_name.clone(),
                    account_type: account.account_type,
                    last_movement_date: last,
                    in_doubt_from,
                    unmatched_payment_date: proof,
                })
        })
        .collect();
    behind.sort_by(|one, other| {
        let key = |one: &AccountBehind| (one.in_doubt_from, one.last_movement_date);
        let by_date = key(one).cmp(&key(other));
        by_date.then_with(|| one.account_id.cmp(&other.account_id))
    });
    behind
}

/// The month of the last movement of an account that stopped, when enough of it
/// is missing; otherwise the one after. Counted to the end of the month: up to
/// the last movement of the others there are always enough days.
fn in_doubt_from(last: Date) -> Option<Month> {
    let days_in_month = last.month().length(last.year());
    let to_the_end = Duration::days(i64::from(days_in_month - last.day()));
    let month = Month::of(last)?;
    if to_the_end >= DAYS_STOPPED {
        Some(month)
    } else {
        month.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::Money;

    use AccountType::{Checking, CreditCard};

    fn day(text: &str) -> Date {
        let mut parts = text.split('-').map(|part| part.parse::<i32>().unwrap());
        let mut next = || parts.next().unwrap();
        let (year, month, day) = (next(), next() as u8, next() as u8);
        Date::from_calendar_date(year, month.try_into().unwrap(), day).unwrap()
    }

    fn account(position: usize, account_type: AccountType, last: Option<Date>) -> Account {
        Account {
            account_id: position.to_string(),
            account_name: format!("Account {position}"),
            account_type,
            movement_dates: last.map(|last| (day("2020-01-01"), last)),
            // Each brought on the day of its last movement.
            last_imported_on: last,
        }
    }

    fn accounts(ends: &[(AccountType, Date)]) -> Vec<Account> {
        let one = |(position, (account_type, last)): (usize, &(AccountType, Date))| {
            account(position, *account_type, Some(*last))
        };
        ends.iter().enumerate().map(one).collect()
    }

    fn paid(date: Date) -> CardPayment {
        CardPayment {
            account_id: "0".into(),
            is_on_card: false,
            movement_date: date,
            amount: Money::from_cents(-5),
        }
    }

    /// The positions of the accounts behind and from which month.
    fn found(accounts: &[Account], paid_on: &[Date], to: Option<&str>) -> Vec<(String, String)> {
        let payments: Vec<_> = paid_on.iter().copied().map(paid).collect();
        let unpaired: Vec<_> = payments.iter().collect();
        accounts_behind(accounts, &unpaired, to.map(|to| to.parse().unwrap()))
            .into_iter()
            .map(|one| (one.account_id, one.in_doubt_from.to_string()))
            .collect()
    }

    fn is_told(ends: &[(AccountType, Date)], paid_on: &[Date], position: usize) -> bool {
        let found = found(&accounts(ends), paid_on, None);
        found.iter().any(|(id, _)| *id == position.to_string())
    }

    // SP-020/TC-2, TC-3 and TC-4, Behavior 1
    #[test]
    fn sp020_when_an_account_is_behind() {
        let end = day("2026-05-30");
        let after = |days: i64| end + Duration::days(days);
        for (days, card, one_of_two) in [
            (-10, false, false),
            (0, false, false),
            (6, false, false),
            (7, true, true),
            (30, true, true),
            (89, true, true),
            (90, false, false),
            (400, false, false),
        ] {
            let reference = after(days);
            let with_a_card = [(Checking, reference), (CreditCard, end)];
            assert_eq!(is_told(&with_a_card, &[], 1), card, "card, {days}");
            let two = [(Checking, end), (Checking, reference)];
            assert_eq!(is_told(&two, &[], 0), one_of_two, "one of two, {days}");
            // The only one never stops being told, once it stopped.
            let only = [(Checking, end), (CreditCard, reference)];
            assert_eq!(is_told(&only, &[], 0), days >= 7, "only one, {days}");
        }
    }

    // SP-020/TC-2, Behavior 1
    #[test]
    fn sp020_a_bill_paid_later_proves_that_the_card_is_used() {
        let end = day("2026-05-30");
        let after = |days: i64| end + Duration::days(days);
        let ends = [
            (Checking, after(200)),
            (CreditCard, end),
            (CreditCard, after(-1)),
        ];
        for (days, first, second) in [
            (-20, false, false),
            (49, false, false),
            (50, false, true),
            (51, true, true),
            (150, true, true),
        ] {
            let paid_on = [after(-40), after(days)];
            assert_eq!(is_told(&ends, &paid_on, 1), first, "{days}");
            // It cannot be given to one of the cards: it counts for each.
            assert_eq!(is_told(&ends, &paid_on, 2), second, "{days}");
        }
        // It says nothing of a card that did not stop, nor of another account.
        let going_on = [(Checking, after(6)), (CreditCard, end)];
        assert!(!is_told(&going_on, &[after(60)], 1));
        let checking = [(Checking, end), (Checking, after(200))];
        assert!(!is_told(&checking, &[after(150)], 0));
    }

    // SP-020, Behavior 1; QA of cycle 09, finding 2.
    #[test]
    fn sp020_an_account_as_new_as_those_ahead_is_not_behind() {
        let end = day("2026-08-18");
        let after = |days: i64| end + Duration::days(days);
        let brought = |of_first: i64, days_ahead: i64, others: &[(i64, i64)]| {
            let mut accounts = vec![account(0, Checking, Some(end))];
            accounts[0].last_imported_on = Some(after(of_first));
            for (position, (last, imported)) in (1..).zip([(days_ahead, 40)].iter().chain(others)) {
                let mut other = account(position, Checking, Some(after(*last)));
                other.last_imported_on = Some(after(*imported));
                accounts.push(other);
            }
            let told = found(&accounts, &[], None);
            told.iter().any(|(id, _)| id == "0")
        };
        for (of_first, days_ahead, is_told) in [
            (39, 7, true),
            (40, 7, false),
            (41, 7, false),
            (40, 35, false),
            (40, 36, true),
            (400, 36, true),
        ] {
            assert_eq!(
                brought(of_first, days_ahead, &[]),
                is_told,
                "{of_first} {days_ahead}"
            );
        }
        // Those that did not go on after it say nothing by being newer.
        assert!(!brought(40, 13, &[(6, 50), (-20, 60)]));
        assert!(brought(40, 13, &[(7, 50)]));
    }

    // SP-021/TC-2, Behavior 1: from the day after the last movement of the card
    // to fifteen days before the last one of the checking accounts.
    #[test]
    fn sp021_a_bill_that_no_card_has_ends_the_silence_of_a_new_import() {
        let (end, last) = (day("2026-07-27"), day("2026-08-31"));
        let before_last = |days: i64| last - Duration::days(days);
        let proofs = |cards: &[(Date, Date)], paid_on: &[Date]| -> Vec<_> {
            let mut accounts = vec![account(0, Checking, Some(last))];
            // It ends before the other one: only the latest end counts.
            accounts.push(account(1, Checking, Some(before_last(3))));
            for (position, (first, end)) in (2..).zip(cards) {
                let mut card = account(position, CreditCard, None);
                card.movement_dates = Some((*first, *end));
                accounts.push(card);
            }
            for account in &mut accounts {
                account.last_imported_on = Some(last);
            }
            let payments: Vec<_> = paid_on.iter().copied().map(paid).collect();
            let unpaired: Vec<_> = payments.iter().collect();
            let behind = accounts_behind(&accounts, &unpaired, None).into_iter();
            behind
                .map(|one| (one.account_id, one.unmatched_payment_date))
                .collect()
        };
        let long_ago = day("2020-01-01");
        let one = [(long_ago, end)];
        for (paid_on, is_proof) in [
            (end, false),
            (end + Duration::days(1), true),
            (before_last(15), true),
            (before_last(14), false),
        ] {
            let expected = is_proof.then(|| ("2".to_string(), Some(paid_on)));
            let told = proofs(&one, &[paid_on]);
            assert_eq!(told, expected.as_slice(), "{paid_on}");
        }
        // Two cards that stopped: it is a proof for each, by its own end.
        let two = [(long_ago, end), (long_ago, before_last(20))];
        let bill = before_last(18);
        let told = |position: &str| (position.to_string(), Some(bill));
        assert_eq!(proofs(&two, &[bill]), [told("2"), told("3")]);
        assert_eq!(proofs(&two, &[before_last(20)]).len(), 1);
        // One replaced by the other, as before: only a bill old enough to be in
        // the new card brings it back.
        let replaced = [(long_ago, end), (end, last)];
        assert_eq!(proofs(&replaced, &[]), []);
        assert_eq!(proofs(&replaced, &[before_last(14)]), []);
        assert_eq!(proofs(&replaced, &[before_last(15)]).len(), 1);
        let ended = [(long_ago, end), (end, before_last(3))];
        assert_eq!(proofs(&ended, &[before_last(16)]), []);
    }

    // SP-020, Behavior 1: against what each account is seen from.
    #[test]
    fn sp020_an_account_is_compared_with_those_that_can_tell() {
        let (end, later) = (day("2026-05-30"), day("2026-06-30"));
        // A card is not behind another card.
        assert_eq!(
            found(
                &accounts(&[(CreditCard, end), (CreditCard, later)]),
                &[],
                None
            ),
            []
        );
        assert_eq!(found(&accounts(&[(Checking, end)]), &[], None), []);
        let with_empty = |empty| {
            vec![
                account(0, Checking, Some(end)),
                account(1, empty, None),
                account(2, CreditCard, Some(end + Duration::days(100))),
            ]
        };
        // An account without movements is no reference and never behind, and
        // does not make another one a checking account that can be missed.
        for empty in [Checking, CreditCard] {
            let told = found(&with_empty(empty), &[], None);
            assert_eq!(told, [("0".to_string(), "2026-06".to_string())]);
        }
    }

    // SP-020, Behavior 2
    #[test]
    fn sp020_from_which_month_there_is_doubt() {
        for (last, others, expected) in [
            // The examples of the spec: 1 day missing, and 11.
            ("2026-05-30", "2026-08-27", "2026-06"),
            ("2026-05-20", "2026-08-17", "2026-05"),
            // 6 and 7 days to the end of the month.
            ("2026-05-25", "2026-08-01", "2026-06"),
            ("2026-05-24", "2026-08-01", "2026-05"),
            // Up to the last movement of the others, in the same month.
            ("2026-05-10", "2026-05-17", "2026-05"),
            ("2026-05-31", "2026-06-07", "2026-06"),
            // February, of a leap year and of another.
            ("2028-02-22", "2028-03-31", "2028-02"),
            ("2028-02-23", "2028-03-31", "2028-03"),
            ("2026-02-21", "2026-03-31", "2026-02"),
            ("2026-02-22", "2026-03-31", "2026-03"),
            ("2025-12-31", "2026-01-31", "2026-01"),
        ] {
            let ends = accounts(&[(CreditCard, day(last)), (Checking, day(others))]);
            let told = found(&ends, &[], None);
            assert_eq!(told, [("0".to_string(), expected.to_string())], "{last}");
        }
    }

    // SP-020, Behavior 3
    #[test]
    fn sp020_only_those_in_doubt_up_to_the_end_asked() {
        let all = accounts(&[
            (CreditCard, day("2026-06-10")),
            (Checking, day("2026-08-31")),
            (CreditCard, day("2026-06-05")),
            (Checking, day("2026-07-31")),
        ]);
        let positions = |to| -> Vec<String> {
            let found = found(&all, &[], to);
            found.into_iter().map(|(id, _)| id).collect()
        };
        assert_eq!(positions(None), ["2", "0", "3"], "the first in doubt first");
        assert_eq!(positions(Some("2026-08")), ["2", "0", "3"]);
        assert_eq!(positions(Some("2026-07")), ["2", "0"]);
        assert_eq!(positions(Some("2026-06")), ["2", "0"]);
        assert_eq!(positions(Some("2026-05")), [""; 0]);
    }
}
