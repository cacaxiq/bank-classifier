//! A file that is mostly money in may be a card export, whose purchases are
//! positive: the person confirms it (ADR 0016).

use super::row::StatementRow;
use crate::shared::Direction;

/// With fewer rows than this, a month of payments and refunds looks like one
/// of purchases.
const MIN_ROWS_TO_TELL: usize = 5;

/// Whether, of the rows whose amount is not zero, more than half are money in.
pub(super) fn is_mostly_money_in<'a>(rows: impl IntoIterator<Item = &'a StatementRow>) -> bool {
    let (money_in, money_out) = count_sides(rows);
    money_in > money_out
}

/// Whether positive amounts are the spending of a card, by the rows as the file
/// has them: most rows of a card are purchases. Nothing when they do not tell:
/// a few rows, or less than three in four on one side.
pub(super) fn sign_shown<'a>(rows: impl IntoIterator<Item = &'a StatementRow>) -> Option<bool> {
    let (positive, negative) = count_sides(rows);
    let all = positive + negative;
    let is_clear = all >= MIN_ROWS_TO_TELL && positive.max(negative) * 4 >= all * 3;
    is_clear.then_some(positive > negative)
}

/// Rows of money in and of money out.
fn count_sides<'a>(rows: impl IntoIterator<Item = &'a StatementRow>) -> (usize, usize) {
    let (mut money_in, mut money_out) = (0, 0);
    for row in rows {
        match side(row) {
            None => {}
            Some(Direction::In) => money_in += 1,
            Some(Direction::Out) => money_out += 1,
        }
    }
    (money_in, money_out)
}

/// The side of a row; an amount of zero is on neither.
pub(super) fn side(row: &StatementRow) -> Option<Direction> {
    (row.amount.cents() != 0).then(|| row.amount.direction())
}

#[cfg(test)]
mod tests {
    use time::{Date, Month};

    use super::*;
    use crate::shared::Money;

    #[test]
    fn more_than_half_of_the_amounts_that_are_not_zero() {
        for (cents, expected) in [
            (&[][..], false),
            (&[0], false),
            (&[1], true),
            (&[-1], false),
            // Rows are counted, not amounts.
            (&[1, 1, -1_000], true),
            (&[1_000, -1, -1], false),
            // Exactly half.
            (&[1, -1], false),
            // Zeros are on neither side.
            (&[1, 0, 0, 0], true),
            (&[1, -1, 0], false),
        ] {
            let rows: Vec<_> = cents
                .iter()
                .map(|cents| StatementRow {
                    number: 1,
                    movement_date: Date::from_calendar_date(2026, Month::March, 5).unwrap(),
                    description: "LOJA".into(),
                    amount: Money::from_cents(*cents),
                })
                .collect();
            assert_eq!(is_mostly_money_in(&rows), expected, "{cents:?}");
        }
    }
}
