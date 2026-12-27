//! Reading a statement file with a mapping (SP-003, Behaviors 4a to 6).
//! Nothing here touches the store.

use super::mapping::ColumnMapping;
use super::money_in::is_mostly_money_in;
use super::row::{read_rows, ColumnPositions, RejectReason, StatementRow};
use super::statement::{StatementLine, StatementReader, StatementUnreadable};
use super::table::{find_table, ColumnNameSource, StatementTable, TableRefused};

const SAMPLE_ROWS: usize = 10;

/// Why a file cannot be previewed or imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementRefused {
    Unreadable(StatementUnreadable),
    /// The mapping names a header or a column the file does not have.
    MappingInvalid,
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
    /// The first rows as text.
    pub sample_rows: Vec<Vec<String>>,
    pub row_count: usize,
    pub ignored_line_count: u32,
    pub proposed_mapping: Option<ColumnMapping>,
    /// How the same rows are read, when a mapping applies.
    pub interpreted_rows: Option<Vec<InterpretedRow>>,
    /// Of the whole file, when a mapping applies.
    pub mostly_money_in: Option<bool>,
}

pub struct InterpretedRow {
    pub number: u32,
    pub reading: Result<StatementRow, RejectReason>,
}

/// Shows how a file is read. Stores nothing.
pub struct PreviewStatementFile<'a> {
    pub reader: &'a dyn StatementReader,
    pub column_names: &'a dyn ColumnNameSource,
}

impl PreviewStatementFile<'_> {
    pub fn run(
        &self,
        file: &[u8],
        mapping: Option<&ColumnMapping>,
    ) -> Result<StatementPreview, StatementRefused> {
        let table = open_table(self.reader, self.column_names, file, mapping)?;
        let readings = mapping
            .or(table.proposed_mapping.as_ref())
            .map(|mapping| read_table(&table, mapping))
            .transpose()?;
        let mostly_money_in = readings
            .as_ref()
            .map(|readings| is_mostly_money_in(readings.iter().flatten()));
        let interpreted_rows = readings.map(|readings| {
            table
                .rows
                .iter()
                .zip(readings)
                .take(SAMPLE_ROWS)
                .map(|(line, reading)| InterpretedRow {
                    number: line.number,
                    reading,
                })
                .collect()
        });
        let sample_rows = table
            .rows
            .iter()
            .take(SAMPLE_ROWS)
            .map(|line| cells(line, table.columns.len()))
            .collect();
        Ok(StatementPreview {
            header_row: table.header_row,
            sample_rows,
            row_count: table.rows.len(),
            ignored_line_count: table.ignored_line_count,
            interpreted_rows,
            mostly_money_in,
            proposed_mapping: table.proposed_mapping,
            columns: table.columns,
        })
    }
}

/// Every row of the table: the ones that were read, at least one, and the
/// ones that were not.
pub struct ReadStatement {
    pub rows: Vec<StatementRow>,
    pub rejected: Vec<RejectedRow>,
}

/// A row that is not imported. It is told to the person and never stored.
pub struct RejectedRow {
    pub number: u32,
    pub reason: RejectReason,
    pub cells: Vec<String>,
}

/// The first half of an import: everything that needs no store.
pub struct ReadStatementFile<'a> {
    pub reader: &'a dyn StatementReader,
    pub column_names: &'a dyn ColumnNameSource,
}

impl ReadStatementFile<'_> {
    pub fn run(
        &self,
        file: &[u8],
        mapping: &ColumnMapping,
        money_in_confirmed: bool,
    ) -> Result<ReadStatement, StatementRefused> {
        let table = open_table(self.reader, self.column_names, file, Some(mapping))?;
        let mut rows = Vec::new();
        let mut rejected = Vec::new();
        for (line, reading) in table.rows.iter().zip(read_table(&table, mapping)?) {
            match reading {
                Ok(row) => rows.push(row),
                Err(reason) => rejected.push(RejectedRow {
                    number: line.number,
                    reason,
                    cells: cells(line, table.columns.len()),
                }),
            }
        }
        if rows.is_empty() {
            return Err(StatementRefused::NoReadableRows);
        }
        if is_mostly_money_in(&rows) && !money_in_confirmed {
            return Err(StatementRefused::MoneyInUnconfirmed);
        }
        Ok(ReadStatement { rows, rejected })
    }
}

fn open_table(
    reader: &dyn StatementReader,
    column_names: &dyn ColumnNameSource,
    file: &[u8],
    mapping: Option<&ColumnMapping>,
) -> Result<StatementTable, StatementRefused> {
    let lines = reader.read(file)?;
    let chosen_header = mapping.map(|mapping| mapping.header_row);
    Ok(find_table(
        lines,
        &column_names.column_names(),
        chosen_header,
    )?)
}

/// Reads every row, so that the decimal convention is the one of the file.
fn read_table(
    table: &StatementTable,
    mapping: &ColumnMapping,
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
        amount: position(&mapping.amount_column)?,
        count: table.columns.len(),
    };
    Ok(read_rows(&table.rows, positions))
}

/// The row as text: one cell per column, and what there is beyond them.
fn cells(line: &StatementLine, column_count: usize) -> Vec<String> {
    let filled = line
        .fields
        .iter()
        .rposition(|field| !field.is_empty())
        .map_or(0, |last| last + 1);
    let mut cells = line.fields.clone();
    cells.resize(filled.max(column_count), String::new());
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_a_cell_for_every_column_and_loses_no_text() {
        let line = |fields: &[&str]| StatementLine {
            number: 1,
            fields: fields.iter().map(|field| field.to_string()).collect(),
        };
        assert_eq!(cells(&line(&["a"]), 3), ["a", "", ""]);
        assert_eq!(cells(&line(&["a", "b", "", "", ""]), 3), ["a", "b", ""]);
        assert_eq!(cells(&line(&["a", "", "", "d", ""]), 3), ["a", "", "", "d"]);
    }
}
