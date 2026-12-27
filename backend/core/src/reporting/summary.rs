//! The figures of a period (architecture 5.2). Never stored: calculated from
//! the transactions at every reading (ADR 0006).

use time::Date;

use super::accounts_behind::{what_may_be_missing, AccountBehind};
use super::card_payments::OlderCardPayments;
use super::groups::{top_groups, Group};
use super::{CategorizedTransactionReader, CountedAs, TransactionFilter};
use crate::categorization::{CardPaymentCategories, CategoryKind};
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{normalize, Direction, Money, Month};

/// 100%, in basis points.
const WHOLE: i128 = 10_000;

/// Which transactions the figures cover; without a filter, all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SummaryFilter {
    pub account_id: Option<String>,
    /// The first and the last month, both included.
    pub from: Option<Month>,
    pub to: Option<Month>,
}

/// What moved in one category, in one direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryAmount {
    pub category_id: String,
    pub category_name: String,
    pub kind: CategoryKind,
    pub fixed_commitment: bool,
    pub direction: Direction,
    pub transaction_count: u32,
    pub sum: Money,
    /// Of the oldest and of the newest transaction.
    pub first_date: Date,
    pub last_date: Date,
}

/// One line of a side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryTotal {
    pub category_id: String,
    pub category_name: String,
    pub kind: CategoryKind,
    /// Positive on both sides, unless refunds are more than the spending.
    pub total: Money,
    /// Of the total of the side. The lines of a side add up to exactly
    /// 10 000; all are 0 when the total of the side is zero.
    pub share_basis_points: i64,
    pub transaction_count: u32,
    pub fixed_commitment: bool,
}

/// Transactions told apart from the two sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementTotals {
    pub transaction_count: u32,
    pub money_in: Money,
    /// As a positive amount.
    pub money_out: Money,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Summary {
    /// Of the oldest and of the newest transaction in scope, internal
    /// transfers included; absent when there is none.
    pub first_movement_date: Option<Date>,
    pub last_movement_date: Option<Date>,
    pub income: Money,
    pub spending: Money,
    pub balance: Money,
    /// The largest total first.
    pub income_by_category: Vec<CategoryTotal>,
    pub spending_by_category: Vec<CategoryTotal>,
    pub fixed_commitments: Money,
    pub other_spending: Money,
    /// Absent when there is no income.
    pub fixed_commitments_share_of_income_basis_points: Option<i64>,
    pub internal_transfers: MovementTotals,
    pub older_card_payments: Option<OlderCardPayments>,
    pub accounts_behind: Vec<AccountBehind>,
    pub uncategorized: MovementTotals,
    /// Where most money went out to: 10 at most, the largest total first.
    pub top_spending_groups: Vec<Group>,
}

/// The figures of the current owner for a filter.
pub struct GetSummary<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
    pub card_payment_categories: &'a dyn CardPaymentCategories,
}

impl GetSummary<'_> {
    pub fn run(&self, filter: &SummaryFilter) -> Result<Summary, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let mut summary = Summary::of(&self.transactions.amounts(&owner, filter)?);
        let categories = self.card_payment_categories;
        let missing = what_may_be_missing(self.transactions, categories, &owner, filter)?;
        summary.older_card_payments = missing.older_card_payments;
        summary.accounts_behind = missing.accounts_behind;
        // The list behind the figure of a group.
        let spent = TransactionFilter {
            account_id: filter.account_id.clone(),
            from: filter.from,
            to: filter.to,
            direction: Some(Direction::Out),
            counted_as: Some(CountedAs::Counted),
            ..TransactionFilter::default()
        };
        summary.top_spending_groups = top_groups(self.transactions.listed(&owner, &spent)?);
        Ok(summary)
    }
}

impl Summary {
    /// `amounts` has what moved in each category, in each direction. The older
    /// payments of a card, the accounts behind and the groups are not told by
    /// them.
    pub fn of(amounts: &[CategoryAmount]) -> Self {
        let income_by_category = side(amounts, CountedAs::Income, 1);
        let spending_by_category = side(amounts, CountedAs::Spending, -1);
        let income = total(&income_by_category);
        let spending = total(&spending_by_category);
        let fixed_commitments = total(
            spending_by_category
                .iter()
                .filter(|line| line.fixed_commitment),
        );
        Summary {
            first_movement_date: amounts.iter().map(|amount| amount.first_date).min(),
            last_movement_date: amounts.iter().map(|amount| amount.last_date).max(),
            income: Money::from_cents(income),
            spending: Money::from_cents(spending),
            balance: Money::from_cents(income - spending),
            fixed_commitments: Money::from_cents(fixed_commitments),
            other_spending: Money::from_cents(spending - fixed_commitments),
            fixed_commitments_share_of_income_basis_points: share(fixed_commitments, income),
            internal_transfers: MovementTotals::of(amounts, CategoryKind::InternalTransfer),
            older_card_payments: None,
            accounts_behind: Vec::new(),
            uncategorized: MovementTotals::of(amounts, CategoryKind::Uncategorized),
            top_spending_groups: Vec::new(),
            income_by_category,
            spending_by_category,
        }
    }
}

impl MovementTotals {
    fn of(amounts: &[CategoryAmount], kind: CategoryKind) -> Self {
        let mut totals = MovementTotals {
            transaction_count: 0,
            money_in: Money::from_cents(0),
            money_out: Money::from_cents(0),
        };
        for amount in amounts.iter().filter(|amount| amount.kind == kind) {
            totals.transaction_count += amount.transaction_count;
            let cents = amount.sum.cents();
            let (side, cents) = match amount.direction {
                Direction::In => (&mut totals.money_in, cents),
                Direction::Out => (&mut totals.money_out, -cents),
            };
            *side = Money::from_cents(side.cents() + cents);
        }
        totals
    }
}

/// The lines of one side, the largest total first. `sign` is -1 where money
/// out makes the total grow; a refund then reduces it.
fn side(amounts: &[CategoryAmount], counted_as: CountedAs, sign: i64) -> Vec<CategoryTotal> {
    let mut lines: Vec<CategoryTotal> = Vec::new();
    for amount in amounts {
        if !counted_as.includes(amount.kind, amount.direction) {
            continue;
        }
        let cents = sign * amount.sum.cents();
        let known = lines
            .iter_mut()
            .find(|line| line.category_id == amount.category_id);
        match known {
            Some(line) => {
                line.total = Money::from_cents(line.total.cents() + cents);
                line.transaction_count += amount.transaction_count;
            }
            None => lines.push(CategoryTotal {
                category_id: amount.category_id.clone(),
                category_name: amount.category_name.clone(),
                kind: amount.kind,
                total: Money::from_cents(cents),
                share_basis_points: 0,
                transaction_count: amount.transaction_count,
                fixed_commitment: amount.fixed_commitment,
            }),
        }
    }
    lines.sort_by(|one, other| {
        let by_total = other.total.cmp(&one.total);
        by_total.then_with(|| normalize(&one.category_name).cmp(&normalize(&other.category_name)))
    });
    let totals: Vec<_> = lines.iter().map(|line| line.total.cents()).collect();
    for (line, share) in lines.iter_mut().zip(shares(&totals)) {
        line.share_basis_points = share;
    }
    lines
}

fn total<'a>(lines: impl IntoIterator<Item = &'a CategoryTotal>) -> i64 {
    lines.into_iter().map(|line| line.total.cents()).sum()
}

/// The share of each total in their sum, in basis points, rounded by largest
/// remainder: they add up to exactly 10 000. All are 0 when the sum is zero.
fn shares(totals: &[i64]) -> Vec<i64> {
    let sum: i128 = totals.iter().map(|total| i128::from(*total)).sum();
    if sum == 0 {
        return vec![0; totals.len()];
    }
    let parts = totals
        .iter()
        // With the sign of the sum, so that the divisor is positive.
        .map(|total| i128::from(*total) * WHOLE * sum.signum());
    let divisor = sum.abs();
    let mut shares: Vec<i128> = parts.clone().map(|part| part.div_euclid(divisor)).collect();
    let remainders: Vec<_> = parts.map(|part| part.rem_euclid(divisor)).collect();
    // Of equal remainders, the first line; there are fewer missing than lines.
    let mut order: Vec<_> = (0..totals.len()).collect();
    order.sort_by_key(|index| std::cmp::Reverse(remainders[*index]));
    let missing = WHOLE - shares.iter().sum::<i128>();
    for (_, index) in (0..missing).zip(order) {
        shares[index] += 1;
    }
    shares.into_iter().map(basis_points).collect()
}

/// `part` in `whole`, in basis points, rounded to the nearest; nothing when
/// `whole` is zero.
pub(super) fn share(part: i64, whole: i64) -> Option<i64> {
    if whole == 0 {
        return None;
    }
    let (part, whole) = (i128::from(part) * WHOLE, i128::from(whole));
    let size = whole.abs();
    let doubled = 2 * part * whole.signum() + size;
    Some(basis_points(doubled.div_euclid(2 * size)))
}

/// Amounts of cents that fit an `i64` against a tiny whole may not; the share
/// is then as large as it can be written.
fn basis_points(value: i128) -> i64 {
    i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn march(day: u8) -> Date {
        Date::from_calendar_date(2026, time::Month::March, day).unwrap()
    }

    fn amount(name: &str, kind: CategoryKind, cents: i64, count: u32) -> CategoryAmount {
        let sum = Money::from_cents(cents);
        CategoryAmount {
            category_id: format!("id of {name}"),
            category_name: name.into(),
            kind,
            fixed_commitment: false,
            direction: sum.direction(),
            transaction_count: count,
            sum,
            first_date: march(5),
            last_date: march(5),
        }
    }

    fn lines(side: &[CategoryTotal]) -> Vec<(&str, i64, u32)> {
        side.iter()
            .map(|line| {
                (
                    line.category_name.as_str(),
                    line.total.cents(),
                    line.transaction_count,
                )
            })
            .collect()
    }

    #[test]
    fn a_refund_reduces_the_spending_of_its_category() {
        let summary = Summary::of(&[
            amount("Compras", CategoryKind::Spending, 1_000, 1),
            amount("Compras", CategoryKind::Spending, -5_000, 3),
            amount("Salário", CategoryKind::Income, 90_000, 1),
            // A correction downwards.
            amount("Salário", CategoryKind::Income, -500, 1),
        ]);
        assert_eq!(
            lines(&summary.spending_by_category),
            [("Compras", 4_000, 4)]
        );
        assert_eq!(lines(&summary.income_by_category), [("Salário", 89_500, 2)]);
        assert_eq!(summary.balance.cents(), 85_500);
    }

    #[test]
    fn internal_transfers_are_on_neither_side_and_told_apart() {
        let summary = Summary::of(&[
            amount("Cartão", CategoryKind::InternalTransfer, -700, 2),
            amount("Entre contas", CategoryKind::InternalTransfer, -50, 1),
            amount("Entre contas", CategoryKind::InternalTransfer, 300, 1),
        ]);
        assert_eq!(lines(&summary.spending_by_category), []);
        assert_eq!(lines(&summary.income_by_category), []);
        assert_eq!(summary.balance.cents(), 0);
        let expected = MovementTotals {
            transaction_count: 4,
            money_in: Money::from_cents(300),
            money_out: Money::from_cents(750),
        };
        assert_eq!(summary.internal_transfers, expected);
        assert_eq!(summary.uncategorized.transaction_count, 0);
    }

    #[test]
    fn the_dates_covered_include_internal_transfers() {
        let transfers = CategoryAmount {
            first_date: march(1),
            last_date: march(31),
            ..amount("Cartão", CategoryKind::InternalTransfer, -700, 2)
        };
        let shopping = amount("Compras", CategoryKind::Spending, -100, 1);
        let summary = Summary::of(&[shopping, transfers]);
        assert_eq!(summary.first_movement_date, Some(march(1)));
        assert_eq!(summary.last_movement_date, Some(march(31)));
        assert_eq!(Summary::of(&[]).first_movement_date, None);
        assert_eq!(Summary::of(&[]).last_movement_date, None);
    }

    #[test]
    fn what_is_uncategorized_counts_by_its_sign_on_each_side() {
        let summary = Summary::of(&[
            amount("Por categorizar", CategoryKind::Uncategorized, 200, 1),
            amount("Por categorizar", CategoryKind::Uncategorized, -900, 4),
        ]);
        let name = "Por categorizar";
        assert_eq!(lines(&summary.income_by_category), [(name, 200, 1)]);
        assert_eq!(lines(&summary.spending_by_category), [(name, 900, 4)]);
        let expected = MovementTotals {
            transaction_count: 5,
            money_in: Money::from_cents(200),
            money_out: Money::from_cents(900),
        };
        assert_eq!(summary.uncategorized, expected);
        assert_eq!(summary.balance.cents(), -700);
    }

    #[test]
    fn the_largest_total_is_first_and_equal_ones_are_by_name() {
        let summary = Summary::of(&[
            amount("Viagens", CategoryKind::Spending, -100, 1),
            amount("Água", CategoryKind::Spending, -100, 1),
            amount("Compras", CategoryKind::Spending, -300, 1),
            amount("Reembolsada", CategoryKind::Spending, 50, 1),
        ]);
        assert_eq!(
            lines(&summary.spending_by_category),
            [
                ("Compras", 300, 1),
                ("Água", 100, 1),
                ("Viagens", 100, 1),
                ("Reembolsada", -50, 1),
            ]
        );
    }

    #[test]
    fn fixed_commitments_are_told_from_other_spending() {
        let rent = CategoryAmount {
            fixed_commitment: true,
            ..amount("Habitação", CategoryKind::Spending, -5_000, 1)
        };
        let others = [
            amount("Compras", CategoryKind::Spending, -1_000, 1),
            amount("Por categorizar", CategoryKind::Uncategorized, -500, 1),
        ];
        let without_income = Summary::of(&[&[rent.clone()][..], &others].concat());
        assert_eq!(without_income.fixed_commitments.cents(), 5_000);
        assert_eq!(without_income.other_spending.cents(), 1_500);
        assert_eq!(
            without_income.fixed_commitments_share_of_income_basis_points,
            None
        );
        let salary = amount("Salário", CategoryKind::Income, 15_000, 1);
        let with_income = Summary::of(&[rent, salary]);
        assert_eq!(
            with_income.fixed_commitments_share_of_income_basis_points,
            Some(3_333)
        );
    }

    #[test]
    fn the_shares_of_a_side_add_up_to_exactly_the_whole() {
        for (totals, expected) in [
            (&[1, 1, 1][..], &[3_334, 3_333, 3_333][..]),
            (&[2, 1], &[6_667, 3_333]),
            (&[1; 7], &[1_429, 1_429, 1_429, 1_429, 1_428, 1_428, 1_428]),
            (&[99_999, 1], &[10_000, 0]),
            // A category with more refunds than spending.
            (&[150, -50], &[15_000, -5_000]),
            // More refunds than spending on the whole side.
            (&[50, -150], &[-5_000, 15_000]),
            (&[7], &[10_000]),
            (&[5, -5], &[0, 0]),
            (&[0], &[0]),
            (&[], &[]),
        ] {
            let found = shares(totals);
            assert_eq!(found, expected, "{totals:?}");
            let sum: i64 = totals.iter().sum();
            let whole = if sum == 0 { 0 } else { 10_000 };
            assert_eq!(found.iter().sum::<i64>(), whole, "{totals:?}");
        }
        // No overflow on the way.
        let large = shares(&[i64::MAX / 2, i64::MAX / 2]);
        assert_eq!(large, [5_000, 5_000]);
    }

    #[test]
    fn a_share_of_income_is_rounded_to_the_nearest() {
        for (part, whole, expected) in [
            (1, 3, Some(3_333)),
            (2, 3, Some(6_667)),
            (1, 20_000, Some(1)),
            (3, 1, Some(30_000)),
            (0, 5, Some(0)),
            (5, 0, None),
        ] {
            assert_eq!(share(part, whole), expected, "{part} of {whole}");
        }
    }
}
