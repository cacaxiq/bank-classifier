//! A file that was imported into another account already: nobody notices the
//! wrong account by the figures, which count every movement twice.

use std::collections::HashMap;

use time::OffsetDateTime;

use super::duplicates::{divide, MovementKey};
use super::import::{dates_of, HeldByImport, ImportRepository};
use super::money_in::side;
use super::row::StatementRow;
use super::use_cases::AccountRepository;

use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{Direction, OwnerId};

/// With fewer rows than this the same fee, on the same day in two accounts,
/// looks like the same file.
const MIN_ROWS_TO_ASK: usize = 3;

/// The other account that has most rows of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundElsewhere {
    pub account_id: String,
    pub account_name: String,
    /// Rows of the file that are there and not in the account of the import.
    pub row_count: usize,
    /// All the rows of the file that were read.
    pub file_row_count: usize,
    /// Too much of the file to import it without asking.
    pub needs_confirmation: bool,
    /// The import of that account that holds most of those rows.
    pub import_id: String,
    pub import_file_name: String,
    pub imported_at: OffsetDateTime,
    /// Of `row_count`, those that came with that import.
    pub import_row_count: usize,
    /// How many imports of that account hold any of those rows.
    pub import_count: usize,
}

/// Looks for the rows of a file in the other accounts of the current owner.
pub struct FindElsewhere<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub imports: &'a dyn ImportRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl FindElsewhere<'_> {
    pub fn run(
        &self,
        account_id: &str,
        rows: &[StatementRow],
    ) -> Result<Option<FoundElsewhere>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        find_elsewhere(self.accounts, self.imports, &owner, account_id, rows)
    }
}

/// The account with the most rows, when they are enough to tell.
pub(super) fn find_elsewhere(
    accounts: &dyn AccountRepository,
    imports: &dyn ImportRepository,
    owner: &OwnerId,
    account_id: &str,
    rows: &[StatementRow],
) -> Result<Option<FoundElsewhere>, StoreFailure> {
    let Some(dates) = dates_of(rows) else {
        return Ok(None);
    };
    // What this account holds is not added again, wherever else it is.
    let held = imports.held(owner, account_id, dates.clone())?;
    let (_, new_rows) = divide(rows, held);
    let mut found = None;
    for account in accounts.list(owner)? {
        if account.id == account_id || account.transaction_count == 0 {
            continue;
        }
        let held = imports.held(owner, &account.id, dates.clone())?;
        let rows_there = rows_there(&new_rows, held);
        let most = found.as_ref().map_or(0, |(_, most)| Vec::len(most));
        if rows_there.len() > most {
            found = Some((account, rows_there));
        }
    }
    let Some((account, rows_there)) = found else {
        return Ok(None);
    };
    let row_count = rows_there.len();
    if !is_told(row_count, rows.len()) {
        return Ok(None);
    }
    let by_import = imports.held_by_import(owner, &account.id, dates)?;
    let (most, import_count) = import_with_most(&rows_there, by_import);
    Ok(most.map(|(import, import_row_count)| FoundElsewhere {
        account_id: account.id,
        account_name: account.name,
        row_count,
        file_row_count: rows.len(),
        needs_confirmation: needs_confirmation(row_count, rows.len()),
        import_id: import.import_id,
        import_file_name: import.file_name,
        imported_at: import.imported_at,
        import_row_count,
        import_count,
    }))
}

/// Whether the rows found in another account are worth telling, of all the
/// rows of the file.
fn is_told(found: usize, all: usize) -> bool {
    found >= MIN_ROWS_TO_ASK || found * 2 > all
}

/// Whether so much of the file is in another account that the person says
/// first that these are other movements.
fn needs_confirmation(found: usize, all: usize) -> bool {
    found >= MIN_ROWS_TO_ASK && found * 2 > all
}

/// The import that holds most of the rows, and how many; of two that hold as
/// many, the first one given, which is the newest. And how many imports hold
/// any of them.
fn import_with_most(
    rows: &[StatementRow],
    imports: Vec<HeldByImport>,
) -> (Option<(HeldByImport, usize)>, usize) {
    let mut found: Option<(HeldByImport, usize)> = None;
    let mut import_count = 0;
    for mut import in imports {
        let held = std::mem::take(&mut import.held);
        let count = divide(rows, held).0.len();
        import_count += usize::from(count > 0);
        if count > found.as_ref().map_or(0, |(_, most)| *most) {
            found = Some((import, count));
        }
    }
    (found, import_count)
}

/// The rows that the other account holds, written as it holds them: as they were read or with the
/// contrary sign. With the contrary sign, payments of a card and transfers
/// between own accounts are the two sides of one movement and not the same
/// file: rows of one side only are not counted.
fn rows_there(rows: &[StatementRow], held: HashMap<MovementKey, u32>) -> Vec<StatementRow> {
    let (as_read, _) = divide(rows, held.clone());
    let contrary: Vec<_> = rows.iter().map(StatementRow::inverted).collect();
    let (contrary, _) = divide(&contrary, held);
    let has = |direction| contrary.iter().any(|row| side(row) == Some(direction));
    let is_the_same_file = has(Direction::In) && has(Direction::Out);
    if is_the_same_file && contrary.len() > as_read.len() {
        contrary
    } else {
        as_read
    }
}

#[cfg(test)]
mod tests {
    use time::{Date, Month};

    use super::*;
    use crate::shared::Money;

    // SP-019, Behavior 1
    #[test]
    fn sp019_what_is_told_and_what_is_asked_at_each_limit() {
        for (found, all, told, asked) in [
            (0, 0, false, false),
            (0, 5, false, false),
            (1, 1, true, false),
            (1, 2, false, false),
            (2, 2, true, false),
            (2, 3, true, false),
            (2, 4, false, false),
            (3, 3, true, true),
            (3, 5, true, true),
            // Exactly half.
            (3, 6, true, false),
            (3, 100, true, false),
            (4, 7, true, true),
        ] {
            assert_eq!(is_told(found, all), told, "{found} of {all}");
            assert_eq!(needs_confirmation(found, all), asked, "{found} of {all}");
        }
    }

    // SP-019, Behavior 2
    #[test]
    fn sp019_the_import_with_most_rows_wins_and_of_equal_ones_the_newest() {
        let row = |description: &str| StatementRow {
            number: 1,
            movement_date: Date::from_calendar_date(2026, Month::March, 5).unwrap(),
            description: description.into(),
            amount: Money::from_cents(-100),
        };
        // The newest first, each with how many of CAFE, PÃO and OUTRO.
        let most = |imports: &[[u32; 3]]| {
            let held = imports.iter().enumerate().map(|(position, counts)| {
                let names = ["CAFE", "PÃO", "OUTRO"].map(|name| MovementKey::of(&row(name)));
                HeldByImport {
                    import_id: position.to_string(),
                    file_name: "a.csv".into(),
                    imported_at: OffsetDateTime::UNIX_EPOCH,
                    held: names.into_iter().zip(counts.iter().copied()).collect(),
                }
            });
            let rows = [row("CAFE"), row("CAFE"), row("PÃO")];
            let (most, import_count) = import_with_most(&rows, held.collect());
            let most =
                most.map(|(import, count)| (import.import_id.parse::<usize>().unwrap(), count));
            (most, import_count)
        };
        assert_eq!(most(&[[1, 0, 0], [2, 1, 0], [0, 1, 0]]), (Some((1, 3)), 3));
        assert_eq!(most(&[[0, 0, 9], [1, 1, 0], [2, 0, 0]]), (Some((1, 2)), 2));
        // More equal ones than the file has count only once each.
        assert_eq!(most(&[[1, 1, 0], [9, 0, 9]]), (Some((0, 2)), 2));
        assert_eq!(most(&[[0, 0, 9]]), (None, 0));
        assert_eq!(most(&[]), (None, 0));
    }
}
