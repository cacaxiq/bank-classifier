//! Reading a statement file with a mapping (SP-003, Behaviors 4a to 6).
//! Nothing here touches the store.

use time::Date;

use super::account::AccountType;
use super::column_names::{ColumnNameSource, ColumnNames};
use super::mapping::{AmountColumns, ColumnMapping, NotRemembered};
use super::money_in::{is_mostly_money_in, side, sign_shown};
use super::row::{read_rows, AmountPositions, ColumnPositions, RejectReason, StatementRow};
use super::separation::choose_reading;
use super::statement::{SheetRead, StatementLine, StatementReader, StatementUnreadable};
use super::table::{
    find_table, fit_mapping, not_remembered, reads_half_of_the_amounts, HeaderCandidate,
    StatementTable, TableRefused,
};
use super::use_cases::AccountReading;
use crate::ports::Clock;
use crate::shared::Direction;

const SAMPLE_ROWS: usize = 10;
/// How many of the rows that would be left out are told in a preview.
const REJECTED_ROWS_SHOWN: usize = 100;

/// Why a file cannot be previewed or imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementRefused {
    Unreadable(StatementUnreadable),
    /// None was sent and the account remembers none.
    MappingRequired,
    /// None was sent, and the file has not every column of the remembered one.
    LayoutChanged,
    /// The mapping does not say what a positive amount is.
    SignRequired,
    /// The mapping names a header or a column the file does not have.
    MappingInvalid,
    /// The one amount column of the mapping is a debit or a credit column.
    DebitCreditColumns,
    NoReadableRows,
    /// The file is mostly money in, and the person did not confirm it.
    MoneyInUnconfirmed,
}

impl From<StatementUnreadable> for StatementRefused {
    fn from(reason: StatementUnreadable) -> Self {
        StatementRefused::Unreadable(reason)
    }
}

impl From<TableRefused> for StatementRefused {
    fn from(refused: TableRefused) -> Self {
        match refused {
            TableRefused::Unreadable(reason) => reason.into(),
            TableRefused::HeaderInvalid => StatementRefused::MappingInvalid,
        }
    }
}

/// What the person needs to choose the columns.
pub struct StatementPreview {
    pub header_row: u32,
    pub columns: Vec<String>,
    /// The first rows as text, and the first row of a side they do not show.
    pub sample_rows: Vec<Vec<String>>,
    pub row_count: usize,
    pub ignored_line_count: u32,
    /// The one of the account, with the line of its columns in this file when
    /// it fits.
    pub remembered_mapping: Option<ColumnMapping>,
    /// The file has not every column of the remembered mapping.
    pub layout_changed: bool,
    /// The one sent without a sign, with the sign that the file shows; or, when
    /// the remembered mapping does not fit, the one of the known names.
    pub proposed_mapping: Option<ColumnMapping>,
    /// The columns are known and the file does not show the sign.
    pub sign_undecided: bool,
    /// Why the mapping that applies is not to be remembered.
    pub not_remembered: Option<NotRemembered>,
    /// Every row that can be read, as it is in the file while the sign is
    /// undecided; none when the columns are not known.
    pub rows: Vec<StatementRow>,
    /// How the same rows are read, when a mapping applies: the one sent, the
    /// remembered one or the proposed one, in this order.
    pub interpreted_rows: Option<Vec<InterpretedRow>>,
    /// Of the whole file, when a mapping applies.
    pub mostly_money_in: Option<bool>,
    /// The lines that the person can choose as the header.
    pub header_candidates: Vec<HeaderCandidate>,
    /// Of the whole file, when a mapping applies.
    pub rejected_row_count: Option<u32>,
    /// The first of them.
    pub rejected_rows: Option<Vec<RejectedRow>>,
    /// Nothing for a text.
    pub sheet: Option<SheetRead>,
}

pub struct InterpretedRow {
    pub number: u32,
    pub reading: Result<StatementRow, RejectReason>,
}

/// Shows how a file is read. Stores nothing.
pub struct PreviewStatementFile<'a> {
    pub reader: &'a dyn StatementReader,
    pub column_names: &'a dyn ColumnNameSource,
    pub clock: &'a dyn Clock,
}

impl PreviewStatementFile<'_> {
    pub fn run(
        &self,
        file: &[u8],
        sent: Option<&ColumnMapping>,
        chosen_header: Option<u32>,
        account: &AccountReading,
    ) -> Result<StatementPreview, StatementRefused> {
        let today = self.clock.now().date();
        let names = self.column_names.column_names();
        let lines = choose_reading(self.reader.read(file)?, &names)?;
        let remembered = account.remembered(&names);
        let fitting =
            remembered.and_then(|mapping| fit_mapping(&lines, &names, mapping, chosen_header));
        let known = sent.or(fitting.as_ref());
        let header = known.map(|mapping| mapping.header_row).or(chosen_header);
        let table = find_table(lines, &names, header)?;
        if let Some(sent) = sent {
            check_amount_column(&table, &names, sent)?;
        }
        let to_complete = match (sent, &fitting) {
            (Some(sent), _) if sent.positive_is_spending.is_none() => Some(sent.clone()),
            (_, Some(_)) => None,
            (_, None) => table.proposed_mapping.clone(),
        };
        let proposed_mapping = to_complete
            .map(|mapping| with_sign(&table, mapping, account.account_type, today))
            .transpose()?;
        let applied = known
            .filter(|mapping| mapping.positive_is_spending.is_some())
            .or(proposed_mapping.as_ref());
        let sign_undecided = applied.is_some_and(|mapping| mapping.positive_is_spending.is_none());
        let not_remembered =
            applied.and_then(|mapping| not_remembered(&table.header, &names, mapping));
        let readings = applied
            .map(|mapping| read_table(&table, mapping, today))
            .transpose()?
            .unwrap_or_default();
        let is_read = applied.is_some() && !sign_undecided;
        let mostly_money_in = is_read.then(|| is_mostly_money_in(readings.iter().flatten()));
        let left_out = table.rows.iter().zip(&readings);
        let left_out =
            left_out.filter_map(|(line, reading)| Some((line, *reading.as_ref().err()?)));
        // The reader accepts far fewer lines than this can hold.
        let rejected_row_count =
            is_read.then(|| u32::try_from(left_out.clone().count()).unwrap_or(u32::MAX));
        let rejected_rows = is_read.then(|| {
            let first = left_out.take(REJECTED_ROWS_SHOWN);
            first
                .map(|(line, reason)| RejectedRow::of(line.clone(), reason, table.columns.len()))
                .collect()
        });
        let shown = rows_to_show(table.rows.len(), &readings);
        let interpreted_rows = is_read.then(|| {
            shown
                .iter()
                .map(|index| InterpretedRow {
                    number: table.rows[*index].number,
                    reading: readings[*index].clone(),
                })
                .collect()
        });
        let sample_rows = shown
            .iter()
            .map(|index| cells(table.rows[*index].clone(), table.columns.len()))
            .collect();
        Ok(StatementPreview {
            header_row: table.header_row,
            sample_rows,
            row_count: table.rows.len(),
            ignored_line_count: table.ignored_line_count,
            interpreted_rows,
            rejected_row_count,
            rejected_rows,
            sheet: self.reader.sheet(),
            mostly_money_in,
            layout_changed: remembered.is_some() && fitting.is_none(),
            remembered_mapping: fitting.or_else(|| remembered.cloned()),
            proposed_mapping,
            sign_undecided,
            not_remembered,
            rows: readings.into_iter().flatten().collect(),
            header_candidates: table.candidates,
            columns: table.columns,
        })
    }
}

/// Every row of the table: the ones that were read, at least one, and the
/// ones that were not.
pub struct ReadStatement {
    /// The one it was read with.
    pub mapping: ColumnMapping,
    /// Whether that one came with the request: then it is to be remembered.
    pub is_mapping_sent: bool,
    /// Why it is not to be remembered.
    pub not_remembered: Option<NotRemembered>,
    pub rows: Vec<StatementRow>,
    pub rejected: Vec<RejectedRow>,
}

/// A row that is not imported. It is told to the person and never stored.
pub struct RejectedRow {
    pub number: u32,
    pub reason: RejectReason,
    pub cells: Vec<String>,
}

impl RejectedRow {
    fn of(line: StatementLine, reason: RejectReason, column_count: usize) -> Self {
        RejectedRow {
            number: line.number,
            reason,
            cells: cells(line, column_count),
        }
    }
}

/// The first half of an import: everything that needs no store.
pub struct ReadStatementFile<'a> {
    pub reader: &'a dyn StatementReader,
    pub column_names: &'a dyn ColumnNameSource,
    pub clock: &'a dyn Clock,
}

impl ReadStatementFile<'_> {
    pub fn run(
        &self,
        file: &[u8],
        sent: Option<ColumnMapping>,
        account: &AccountReading,
        money_in_confirmed: bool,
    ) -> Result<ReadStatement, StatementRefused> {
        let names = self.column_names.column_names();
        let known = sent.as_ref().or(account.remembered(&names));
        let known = known.ok_or(StatementRefused::MappingRequired)?;
        if known.positive_is_spending.is_none() {
            return Err(StatementRefused::SignRequired);
        }
        let today = self.clock.now().date();
        let lines = choose_reading(self.reader.read(file)?, &names)?;
        let is_mapping_sent = sent.is_some();
        let fitting = if is_mapping_sent {
            Some(known.clone())
        } else {
            fit_mapping(&lines, &names, known, None)
        };
        let Some(mapping) = fitting else {
            // A file that has no table is told as such, as in the preview.
            find_table(lines, &names, None)?;
            return Err(StatementRefused::LayoutChanged);
        };
        let table = find_table(lines, &names, Some(mapping.header_row))?;
        check_amount_column(&table, &names, &mapping)?;
        let readings = read_table(&table, &mapping, today)?;
        let mut rows = Vec::new();
        let mut rejected = Vec::new();
        // The lines are used up, so that a large file is not in memory twice.
        for (line, reading) in table.rows.into_iter().zip(readings) {
            match reading {
                Ok(row) => rows.push(row),
                Err(reason) => {
                    rejected.push(RejectedRow::of(line, reason, table.columns.len()));
                }
            }
        }
        if rows.is_empty() {
            return Err(StatementRefused::NoReadableRows);
        }
        if is_mostly_money_in(&rows) && !money_in_confirmed {
            return Err(StatementRefused::MoneyInUnconfirmed);
        }
        Ok(ReadStatement {
            not_remembered: not_remembered(&table.header, &names, &mapping),
            mapping,
            is_mapping_sent,
            rows,
            rejected,
        })
    }
}

fn check_amount_column(
    table: &StatementTable,
    names: &ColumnNames,
    mapping: &ColumnMapping,
) -> Result<(), StatementRefused> {
    if reads_half_of_the_amounts(&table.header, names, mapping) {
        return Err(StatementRefused::DebitCreditColumns);
    }
    Ok(())
}

/// The mapping with the sign that the file shows. Banks write the purchases of
/// a card as positive amounts or as negative ones (SP-011, Behavior 2a); in a
/// checking account a negative amount is money out. A debit and a credit column
/// say it themselves.
fn with_sign(
    table: &StatementTable,
    mapping: ColumnMapping,
    account_type: AccountType,
    today: Date,
) -> Result<ColumnMapping, StatementRefused> {
    let positive_is_spending = match (&mapping.amount, account_type) {
        (AmountColumns::DebitCredit { .. }, _) | (_, AccountType::Checking) => Some(false),
        (_, AccountType::CreditCard) => {
            sign_shown(read_table(table, &mapping, today)?.iter().flatten())
        }
    };
    Ok(ColumnMapping {
        positive_is_spending,
        ..mapping
    })
}

/// The positions of the first rows and, after them, of the first one that is
/// money out and the first one that is money in, when they are further down.
fn rows_to_show(row_count: usize, readings: &[Result<StatementRow, RejectReason>]) -> Vec<usize> {
    let first_of = |direction| {
        readings.iter().position(|reading| {
            reading
                .as_ref()
                .is_ok_and(|row| side(row) == Some(direction))
        })
    };
    let mut further: Vec<_> = [Direction::Out, Direction::In]
        .into_iter()
        .filter_map(first_of)
        .filter(|index| *index >= SAMPLE_ROWS)
        .collect();
    further.sort_unstable();
    (0..row_count.min(SAMPLE_ROWS)).chain(further).collect()
}

/// Reads every row, so that the decimal convention is the one of the file. While
/// the sign is undecided, the amounts stay as they are written.
fn read_table(
    table: &StatementTable,
    mapping: &ColumnMapping,
    today: Date,
) -> Result<Vec<Result<StatementRow, RejectReason>>, StatementRefused> {
    let position = |name: &str| {
        table
            .columns
            .iter()
            .position(|column| column == name)
            .ok_or(StatementRefused::MappingInvalid)
    };
    let positions = ColumnPositions {
        date: position(&mapping.date_column)?,
        description: position(&mapping.description_column)?,
        amount: match &mapping.amount {
            AmountColumns::Signed(amount) => AmountPositions::Signed(position(amount)?),
            AmountColumns::DebitCredit { debit, credit } => AmountPositions::DebitCredit {
                debit: position(debit)?,
                credit: position(credit)?,
            },
        },
        count: table.columns.len(),
    };
    let mut readings = read_rows(&table.rows, positions, today);
    if mapping.positive_is_spending == Some(true) {
        for row in readings.iter_mut().flatten() {
            *row = row.inverted();
        }
    }
    Ok(readings)
}

/// The row as text: one cell per column, and what there is beyond them.
fn cells(line: StatementLine, column_count: usize) -> Vec<String> {
    let mut cells = line.fields;
    let filled = cells
        .iter()
        .rposition(|field| !field.is_empty())
        .map_or(0, |last| last + 1);
    cells.resize(filled.max(column_count), String::new());
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> Date {
        Date::from_calendar_date(2026, time::Month::December, 27).unwrap()
    }

    fn names() -> ColumnNames {
        let list = |name: &str| vec![name.to_string()];
        ColumnNames {
            date: list("data"),
            description: list("descricao"),
            amount: list("montante"),
            debit: list("debito"),
            credit: list("credito"),
        }
    }

    /// The table of a file with these amounts.
    fn table(amounts: &[&str]) -> StatementTable {
        let header = ["Data", "Descrição", "Montante"];
        let rows = amounts.iter().map(|amount| ["05-03-2026", "LOJA", amount]);
        let lines = (1..).zip(std::iter::once(header).chain(rows));
        let lines = lines
            .map(|(number, fields)| StatementLine {
                number,
                fields: fields.map(str::to_string).to_vec(),
                numbers: Vec::new(),
                separator: Some(';'),
            })
            .collect();
        find_table(lines, &names(), None).ok().unwrap()
    }

    fn sign(amounts: &[&str], account_type: AccountType) -> Option<bool> {
        let table = table(amounts);
        let proposed = table.proposed_mapping.clone().unwrap();
        let proposed = with_sign(&table, proposed, account_type, today())
            .ok()
            .unwrap();
        proposed.positive_is_spending
    }

    // SP-011, Behavior 2
    #[test]
    fn sp011_the_choice_of_sign_inverts_every_amount() {
        let table = table(&["45.10", "-300.00", "0.00", "x"]);
        let read = |positive_is_spending| -> Vec<_> {
            let mapping = ColumnMapping {
                positive_is_spending: Some(positive_is_spending),
                ..table.proposed_mapping.clone().unwrap()
            };
            let rows = read_table(&table, &mapping, today()).ok().unwrap();
            rows.into_iter()
                .map(|row| row.map(|row| row.amount.cents()).ok())
                .collect()
        };
        assert_eq!(read(false), [Some(4_510), Some(-30_000), Some(0), None]);
        assert_eq!(read(true), [Some(-4_510), Some(30_000), Some(0), None]);
    }

    // SP-011, Behavior 2a, after the QA of cycle 07
    #[test]
    fn sp011_a_clear_majority_of_a_card_file_tells_the_sign() {
        let rows = |positive: usize, negative: usize, others: &[&'static str]| {
            let signed = [vec!["1.00"; positive], vec!["-1.00"; negative]].concat();
            [&signed[..], others].concat()
        };
        for (amounts, expected) in [
            (rows(5, 0, &[]), Some(true)),
            (rows(0, 5, &[]), Some(false)),
            (rows(6, 2, &[]), Some(true)),
            (rows(2, 6, &[]), Some(false)),
            // Not three in four.
            (rows(5, 2, &[]), None),
            (rows(4, 4, &[]), None),
            // Too few, whatever they say.
            (rows(4, 0, &[]), None),
            (rows(1, 1, &[]), None),
            // Zeros are on neither side, and what cannot be read on none.
            (rows(4, 0, &["0.00", "x"]), None),
            (rows(5, 0, &["0.00", "0.00", "x", "-y", "-z"]), Some(true)),
            (rows(0, 0, &["x"]), None),
        ] {
            let of = |account_type| sign(&amounts, account_type);
            assert_eq!(of(AccountType::CreditCard), expected, "{amounts:?}");
            assert_eq!(of(AccountType::Checking), Some(false));
        }
    }

    #[test]
    fn a_row_has_a_cell_for_every_column_and_loses_no_text() {
        let line = |fields: &[&str]| StatementLine {
            number: 1,
            fields: fields.iter().map(|field| field.to_string()).collect(),
            numbers: Vec::new(),
            separator: Some(';'),
        };
        assert_eq!(cells(line(&["a"]), 3), ["a", "", ""]);
        assert_eq!(cells(line(&["a", "b", "", "", ""]), 3), ["a", "b", ""]);
        assert_eq!(cells(line(&["a", "", "", "d", ""]), 3), ["a", "", "", "d"]);
    }
}
