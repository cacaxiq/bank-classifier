//! A file that is mostly money in may be a card export, whose purchases are
//! positive: the person confirms it (ADR 0016).

use super::row::StatementRow;
use crate::shared::Direction;

/// Whether, of the rows whose amount is not zero, more than half are money in.
pub(super) fn is_mostly_money_in<'a>(rows: impl IntoIterator<Item = &'a StatementRow>) -> bool {
    let (mut money_in, mut money_out) = (0_usize, 0_usize);
    for row in rows {
        match row.amount.direction() {
            _ if row.amount.cents() == 0 => {}
            Direction::In => money_in += 1,
            Direction::Out => money_out += 1,
        }
    }
    money_in > money_out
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
