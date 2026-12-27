//! Movements that the account already holds, recognised by count (ADR 0012).

use std::collections::HashMap;

use time::Date;

use super::row::StatementRow;
use crate::shared::Money;

/// What makes two movements of one account equal.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MovementKey {
    pub movement_date: Date,
    pub amount: Money,
    pub description: String,
}

impl MovementKey {
    fn of(row: &StatementRow) -> Self {
        MovementKey {
            movement_date: row.movement_date,
            amount: row.amount,
            description: row.description.clone(),
        }
    }
}

/// The rows to add, in the order of the file. Of the rows equal to each other,
/// as many as the account already holds are skipped, the first ones.
pub(super) fn rows_to_add(
    rows: &[StatementRow],
    mut held: HashMap<MovementKey, u32>,
) -> Vec<&StatementRow> {
    rows.iter()
        .filter(|row| match held.get_mut(&MovementKey::of(row)) {
            Some(count) if *count > 0 => {
                *count -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(number: u32, description: &str) -> StatementRow {
        StatementRow {
            number,
            movement_date: Date::from_calendar_date(2026, time::Month::March, 20).unwrap(),
            description: description.into(),
            amount: Money::from_cents(-120),
        }
    }

    fn added(rows: &[StatementRow], held: &[(&StatementRow, u32)]) -> Vec<u32> {
        let held = held
            .iter()
            .map(|(row, count)| (MovementKey::of(row), *count))
            .collect();
        rows_to_add(rows, held)
            .iter()
            .map(|row| row.number)
            .collect()
    }

    #[test]
    fn as_many_as_the_account_holds_are_skipped_the_first_ones() {
        for (in_file, held, expected) in [
            (2, 0, &[1, 2][..]),
            (2, 1, &[2]),
            (3, 2, &[3]),
            (2, 3, &[]),
            (1, 1, &[]),
        ] {
            let rows: Vec<_> = (1..=in_file).map(|number| row(number, "CAFE")).collect();
            let held = [(&row(9, "CAFE"), held)];
            assert_eq!(added(&rows, &held), expected, "{in_file} in the file");
        }
        assert_eq!(added(&[row(1, "CAFE"), row(2, "CAFE")], &[]), [1, 2]);
    }

    #[test]
    fn sets_do_not_affect_each_other() {
        let rows = [
            row(1, "CAFE"),
            row(2, "PÃO"),
            row(3, "CAFE"),
            row(4, "PÃO"),
            row(5, "OUTRO"),
        ];
        let held = [(&rows[0], 1), (&rows[1], 2)];
        assert_eq!(added(&rows, &held), [3, 5]);
    }

    #[test]
    fn date_amount_and_exact_description_make_a_set() {
        let held = row(1, "CAFÉ");
        let mut other_day = held.clone();
        other_day.movement_date = held.movement_date.next_day().unwrap();
        let mut other_amount = held.clone();
        other_amount.amount = Money::from_cents(120);
        for other in [other_day, other_amount, row(1, "CAFE"), row(1, "café")] {
            assert_eq!(added(&[other], &[(&held, 1)]), [1]);
        }
        assert_eq!(added(std::slice::from_ref(&held), &[(&held, 1)]), [0; 0]);
    }
}
