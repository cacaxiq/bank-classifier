//! The spreadsheet adapter of `StatementReader` (SP-005, Behaviors 1 to 3).
//!
//! The file comes from a stranger. What it says about its own size is never
//! believed: everything is counted while it is read. Only values are read:
//! macros, formulas and links are never looked at.

use std::io::{Cursor, Read};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::OnceLock;
use std::thread;
use std::time::Instant;

use bank_classifier_core::importing::{
    Lines, SheetRead, StatementLine, StatementReader, StatementUnreadable,
};
use bank_classifier_core::shared::clean_name;
use calamine::{
    DataType, ExcelDateTime, Reader, Sheet, SheetType, SheetVisible, Xls, XlsError, XlsOptions,
    Xlsx,
};
use zip::ZipArchive;

use crate::platform::settings::StatementLimits;

/// Of the thread that reads. Written here because the default is not the same
/// on every system.
const STACK_BYTES: usize = 8 * 1024 * 1024;
const BUFFER_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Workbook {
    Xlsx,
    /// Excel 97 to 2003.
    Xls,
}

pub struct SpreadsheetReader {
    limits: StatementLimits,
    workbook: Workbook,
    /// Known when the file was read.
    sheet: OnceLock<SheetRead>,
}

impl StatementReader for SpreadsheetReader {
    /// A spreadsheet is already cut into cells.
    fn read<'a>(
        &'a self,
        file: &'a [u8],
    ) -> Result<Box<dyn Iterator<Item = Lines> + 'a>, StatementUnreadable> {
        Ok(Box::new(std::iter::once_with(|| self.read_lines(file))))
    }

    fn sheet(&self) -> Option<SheetRead> {
        self.sheet.get().cloned()
    }
}

impl SpreadsheetReader {
    pub fn new(workbook: Workbook, limits: StatementLimits) -> Self {
        SpreadsheetReader {
            limits,
            workbook,
            sheet: OnceLock::new(),
        }
    }

    /// Reads on a thread of its own, so that neither a panic of the library nor
    /// a file made to take for ever reaches the request.
    fn read_lines(&self, file: &[u8]) -> Lines {
        let (limits, workbook) = (self.limits, self.workbook);
        let content = file.to_vec();
        let (lines, sheet) = within(limits, move |deadline| match workbook {
            Workbook::Xlsx => read_xlsx(&content, limits, deadline),
            Workbook::Xls => read_xls(&content, limits, deadline),
        })?;
        // The same file read again has the same sheet.
        let _ = self.sheet.set(sheet);
        Ok(lines)
    }
}

type Content = Result<(Vec<StatementLine>, SheetRead), StatementUnreadable>;

/// Runs `read` until the limit of time. A thread cannot be stopped: past the
/// limit it goes on alone, until it looks at the time or ends.
fn within(
    limits: StatementLimits,
    read: impl FnOnce(Deadline) -> Content + Send + 'static,
) -> Content {
    let (sender, receiver) = mpsc::sync_channel(1);
    let deadline = Deadline(Instant::now() + limits.reading_time);
    thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            // Nobody listens when the time is over.
            let _ = sender.send(read(deadline));
        })
        .map_err(|_| StatementUnreadable::WorkbookUnreadable)?;
    receiver
        .recv_timeout(limits.reading_time)
        .unwrap_or_else(|error| {
            Err(match error {
                RecvTimeoutError::Timeout => StatementUnreadable::TooSlow,
                RecvTimeoutError::Disconnected => StatementUnreadable::ReaderPanicked,
            })
        })
}

#[derive(Clone, Copy)]
struct Deadline(Instant);

impl Deadline {
    fn check(self) -> Result<(), StatementUnreadable> {
        if Instant::now() >= self.0 {
            return Err(StatementUnreadable::TooSlow);
        }
        Ok(())
    }
}

/// Cell by cell, so that no table of the size that the sheet declares is made.
fn read_xlsx(file: &[u8], limits: StatementLimits, deadline: Deadline) -> Content {
    measure_archive(file, &limits, deadline)?;
    // The message of the library may quote the file, so it goes nowhere.
    let unreadable = |_| StatementUnreadable::WorkbookUnreadable;
    let mut workbook = Xlsx::new(Cursor::new(file)).map_err(unreadable)?;
    let name = sheet_to_read(workbook.sheets_metadata())?;
    let mut cells = workbook.worksheet_cells_reader(&name).map_err(unreadable)?;
    let mut table = Table::new(limits, deadline);
    while let Some(cell) = cells.next_cell().map_err(unreadable)? {
        table.add(cell.get_position(), cell.get_value())?;
    }
    drop(cells);
    let others = other_sheets(workbook.sheets_metadata(), &name);
    let unread_count = count_with_content(&others, deadline, |other| {
        let mut cells = workbook.worksheet_cells_reader(other).ok()?;
        while let Some(cell) = cells.next_cell().ok()? {
            if has_content(cell.get_value()) || deadline.check().is_err() {
                return Some(true);
            }
        }
        Some(false)
    })?;
    Ok((table.lines, sheet_read(&name, unread_count)))
}

fn is_shown(sheet: &Sheet) -> bool {
    sheet.visible == SheetVisible::Visible && sheet.typ == SheetType::WorkSheet
}

/// The other visible worksheets, by their names.
fn other_sheets(sheets: &[Sheet], read: &str) -> Vec<String> {
    let others = sheets.iter().filter(|sheet| is_shown(sheet));
    let names = others.map(|sheet| sheet.name.clone());
    names.filter(|name| name != read).collect()
}

/// How many of the sheets have content. Excel makes empty ones by itself, and
/// they say nothing. One that cannot be read is counted: nobody knows that it is
/// empty.
fn count_with_content(
    sheets: &[String],
    deadline: Deadline,
    mut has_content: impl FnMut(&str) -> Option<bool>,
) -> Result<u32, StatementUnreadable> {
    let mut count = 0;
    for sheet in sheets {
        deadline.check()?;
        count += u32::from(has_content(sheet).unwrap_or(true));
    }
    deadline.check()?;
    Ok(count)
}

fn has_content(value: &impl DataType) -> bool {
    !text_of(value).0.is_empty()
}

/// The name for the person: the file may have one of any length, and Excel
/// allows 31 characters.
fn sheet_read(name: &str, unread_count: u32) -> SheetRead {
    const LONGEST: usize = 100;
    SheetRead {
        name: clean_name(&name.chars().take(LONGEST).collect::<String>()),
        unread_count,
    }
}

/// The library reads every sheet at once, up to a number of cells.
fn read_xls(file: &[u8], limits: StatementLimits, deadline: Deadline) -> Content {
    let mut options = XlsOptions::default();
    options.max_cells = limits.cells;
    let mut workbook =
        Xls::new_with_options(Cursor::new(file), options).map_err(|error| match error {
            XlsError::CellLimitExceeded { .. } => StatementUnreadable::TooManyCells,
            XlsError::Cfb(_) => StatementUnreadable::NotAWorkbook,
            _ => StatementUnreadable::WorkbookUnreadable,
        })?;
    let name = sheet_to_read(workbook.sheets_metadata())?;
    let range = workbook
        .worksheet_range(&name)
        .map_err(|_| StatementUnreadable::WorkbookUnreadable)?;
    let mut table = Table::new(limits, deadline);
    // The range begins at its first cell with content, not at A1.
    let (first_row, first_column) = range.start().unwrap_or_default();
    for (row, column, value) in range.used_cells() {
        let position = (
            first_row + narrow(row, StatementUnreadable::TooManyLines)?,
            first_column + narrow(column, StatementUnreadable::TooManyFields)?,
        );
        table.add(position, value)?;
    }
    drop(range);
    let others = other_sheets(workbook.sheets_metadata(), &name);
    let unread_count = count_with_content(&others, deadline, |other| {
        let range = workbook.worksheet_range(other).ok()?;
        let has_any = range.used_cells().any(|(.., value)| has_content(value));
        Some(has_any)
    })?;
    Ok((table.lines, sheet_read(&name, unread_count)))
}

fn narrow(index: usize, too_far: StatementUnreadable) -> Result<u32, StatementUnreadable> {
    u32::try_from(index).map_err(|_| too_far)
}

/// Decompresses every entry and counts what comes out, before the library does
/// the same without counting. An archive that is no workbook is told apart.
fn measure_archive(
    file: &[u8],
    limits: &StatementLimits,
    deadline: Deadline,
) -> Result<(), StatementUnreadable> {
    let mut archive =
        ZipArchive::new(Cursor::new(file)).map_err(|_| StatementUnreadable::NotAWorkbook)?;
    if archive.len() > limits.archive_entries {
        return Err(StatementUnreadable::TooManyEntries);
    }
    if !archive.file_names_raw().any(is_workbook_part) {
        return Err(StatementUnreadable::NotAWorkbook);
    }
    let mut buffer = vec![0; BUFFER_BYTES];
    let mut total = 0;
    for index in 0..archive.len() {
        let name = archive.file_names_raw().nth(index).map(last_part_of);
        let name = name.unwrap_or_default();
        let has_styles = name.ends_with(b"styles.xml");
        let mut tags = if has_styles {
            Some(Tags::up_to(limits.styles_tag_bytes))
        } else {
            let has_relations = name.ends_with(b".rels");
            has_relations.then(|| Tags::up_to(limits.relation_tag_bytes))
        };
        let mut names = Names::default();
        let mut size = 0;
        let mut entry = archive
            .by_index(index)
            .map_err(|_| StatementUnreadable::WorkbookUnreadable)?;
        loop {
            deadline.check()?;
            let length = entry
                .read(&mut buffer)
                .map_err(|_| StatementUnreadable::WorkbookUnreadable)?;
            if length == 0 {
                break;
            }
            total += length;
            size += length;
            names.read(&buffer[..length]);
            if let Some(tags) = &mut tags {
                tags.read(&buffer[..length])?;
            }
            let is_too_large = total > limits.uncompressed_bytes
                || names.sheets > limits.sheets
                || (has_styles
                    && (size > limits.styles_bytes || names.cell_formats > limits.cell_formats));
            if is_too_large {
                return Err(StatementUnreadable::TooMuchContent);
            }
        }
    }
    Ok(())
}

/// Counts the elements that the library makes a copy of something for, by their
/// names and in any part: the file chooses which one is its workbook. One inside
/// a comment counts too, so there is no way to hide one.
#[derive(Default)]
struct Names {
    sheets: usize,
    /// Since the first list of them: the formats that styles are made of come
    /// before it, and are not read.
    cell_formats: usize,
    has_cell_formats: bool,
    /// The end of the name being read; nothing outside of one.
    name: Option<Vec<u8>>,
}

impl Names {
    /// Longer than any name that is looked for, with the mark before it.
    const LONGEST: usize = 16;

    fn read(&mut self, bytes: &[u8]) {
        let mut rest = bytes;
        loop {
            let Some(name) = &mut self.name else {
                let Some(start) = rest.iter().position(|byte| *byte == b'<') else {
                    return;
                };
                rest = &rest[start + 1..];
                self.name = Some(Vec::with_capacity(2 * Self::LONGEST));
                continue;
            };
            let Some((byte, after)) = rest.split_first() else {
                return;
            };
            if b" \t\r\n/><".contains(byte) {
                let name = std::mem::take(name);
                self.name = None;
                self.count(&name);
                // It may be the beginning of the next one.
                if *byte == b'<' {
                    continue;
                }
            } else {
                if name.len() == 2 * Self::LONGEST {
                    name.drain(..Self::LONGEST);
                }
                name.push(*byte);
            }
            rest = after;
        }
    }

    fn count(&mut self, name: &[u8]) {
        // Without the prefix, as the library compares it.
        let local = name.rsplit(|byte| *byte == b':').next();
        match local.unwrap_or_default() {
            b"sheet" => self.sheets += 1,
            b"cellXfs" => self.has_cell_formats = true,
            b"xf" if self.has_cell_formats => self.cell_formats += 1,
            _ => {}
        }
    }
}

/// Measures every tag, which holds its values, while the part is read. It cuts
/// the text in the same places as the library: a `>` between quotes ends no tag.
/// What the library could cut in another place is in no file of Excel, and is
/// refused.
struct Tags {
    limit: usize,
    place: Place,
}

#[derive(Clone, Copy)]
enum Place {
    Text,
    /// After a `<`.
    Start,
    /// In a tag of this length, and between two of this quote.
    Tag(usize, Option<u8>),
    /// `</name>`.
    EndTag,
    /// After `<!`.
    Mark,
    /// Until two of the first byte and a `>`; how many of it there are now, and
    /// how many bytes in all.
    Until(u8, usize, usize),
    /// `<?name ?>`: whether the last byte is a `?`, and whether it is the first.
    Instruction(bool, bool),
}

impl Tags {
    fn up_to(limit: usize) -> Self {
        Tags {
            limit,
            place: Place::Text,
        }
    }

    fn read(&mut self, bytes: &[u8]) -> Result<(), StatementUnreadable> {
        for byte in bytes {
            self.place = match (self.place, *byte) {
                (Place::Text, b'<') => Place::Start,
                (Place::Text, _) => Place::Text,
                (Place::Start, b'/') => Place::EndTag,
                (Place::Start, b'!') => Place::Mark,
                (Place::Start, b'?') => Place::Instruction(true, true),
                (Place::Start, b'>') => return Err(StatementUnreadable::WorkbookUnreadable),
                (Place::Start, b'"' | b'\'') => Place::Tag(1, Some(*byte)),
                (Place::Start, _) => Place::Tag(1, None),
                (Place::Tag(..), _) => self.in_tag(*byte)?,
                (Place::EndTag, b'>') => Place::Text,
                (Place::EndTag, b'"' | b'\'') => {
                    return Err(StatementUnreadable::WorkbookUnreadable)
                }
                (Place::EndTag, _) => Place::EndTag,
                (Place::Mark, b'-') => Place::Until(b'-', 0, 0),
                (Place::Mark, b'[') => Place::Until(b']', 0, 0),
                // A definition of the document, or nothing that is known.
                (Place::Mark, _) => return Err(StatementUnreadable::WorkbookUnreadable),
                (Place::Until(b'-', 2.., 3..) | Place::Until(b']', 2.., _), b'>') => Place::Text,
                (Place::Until(mark, run, count), byte) => {
                    let run = if byte == mark { run + 1 } else { 0 };
                    Place::Until(mark, run, count + 1)
                }
                (Place::Instruction(true, true), b'>') => {
                    return Err(StatementUnreadable::WorkbookUnreadable)
                }
                (Place::Instruction(true, false), b'>') => Place::Text,
                (Place::Instruction(..), byte) => Place::Instruction(byte == b'?', false),
            };
        }
        Ok(())
    }

    fn in_tag(&self, byte: u8) -> Result<Place, StatementUnreadable> {
        let Place::Tag(length, quote) = self.place else {
            return Ok(self.place);
        };
        if length >= self.limit {
            return Err(StatementUnreadable::TooMuchContent);
        }
        Ok(match (quote, byte) {
            (None, b'>') => Place::Text,
            (None, b'"' | b'\'') => Place::Tag(length + 1, Some(byte)),
            (Some(open), _) if open == byte => Place::Tag(length + 1, None),
            _ => Place::Tag(length + 1, quote),
        })
    }
}

/// `xl/workbook.xml`, which some programs call `workbook2.xml`. The binary
/// workbook of Excel and the other office files have none.
fn is_workbook_part(name: &[u8]) -> bool {
    let name = last_part_of(name);
    name.starts_with(b"workbook") && name.ends_with(b".xml")
}

/// Without its folder, in lower case, as the library compares the names.
fn last_part_of(name: &[u8]) -> Vec<u8> {
    let last = name.rsplit(|byte| b"/\\".contains(byte)).next();
    last.unwrap_or_default().to_ascii_lowercase()
}

/// The first worksheet that is visible. The library finds a sheet by its name,
/// so with two of one name the other, perhaps a hidden one, could be read.
fn sheet_to_read(sheets: &[Sheet]) -> Result<String, StatementUnreadable> {
    let sheet = sheets
        .iter()
        .find(|sheet| is_shown(sheet))
        .ok_or(StatementUnreadable::NoVisibleSheet)?;
    if sheets
        .iter()
        .filter(|other| other.name == sheet.name)
        .count()
        > 1
    {
        return Err(StatementUnreadable::WorkbookUnreadable);
    }
    Ok(sheet.name.clone())
}

/// The lines of the sheet, as its cells arrive, within the limits.
struct Table {
    limits: StatementLimits,
    deadline: Deadline,
    lines: Vec<StatementLine>,
    last: Option<(u32, u32)>,
    /// One long text can be in many cells and in the file once.
    bytes: usize,
}

impl Table {
    fn new(limits: StatementLimits, deadline: Deadline) -> Self {
        Table {
            limits,
            deadline,
            lines: Vec::new(),
            last: None,
            bytes: 0,
        }
    }

    fn add(
        &mut self,
        (row, column): (u32, u32),
        value: &impl DataType,
    ) -> Result<(), StatementUnreadable> {
        self.deadline.check()?;
        // A cell written twice has two values, and Excel refuses such a file.
        if self.last.is_some_and(|last| last >= (row, column)) {
            return Err(StatementUnreadable::LineUnreadable);
        }
        self.last = Some((row, column));
        let (text, is_number) = text_of(value);
        // A cell with only a format is as good as none, however far it is.
        if text.is_empty() {
            return Ok(());
        }
        let (row_index, index) = (row as usize, column as usize);
        if row_index >= self.limits.lines {
            return Err(StatementUnreadable::TooManyLines);
        }
        if index >= self.limits.fields {
            return Err(StatementUnreadable::TooManyFields);
        }
        if text.chars().count() > self.limits.characters {
            return Err(StatementUnreadable::FieldTooLong);
        }
        // As in a text file.
        if text.contains(|one: char| one.is_control() && !"\t\r\n".contains(one)) {
            return Err(StatementUnreadable::LineUnreadable);
        }
        self.bytes += text.len();
        if self.bytes > self.limits.uncompressed_bytes {
            return Err(StatementUnreadable::TooMuchContent);
        }

        // The number that Excel shows beside the row.
        let number = row + 1;
        if self.lines.last().is_none_or(|line| line.number != number) {
            self.lines.push(StatementLine {
                number,
                fields: Vec::new(),
                numbers: Vec::new(),
                separator: None,
            });
        }
        let line = self.lines.last_mut().expect("just added");
        line.fields.resize(index, String::new());
        line.fields.push(text);
        if is_number {
            line.numbers.push(index);
        }
        Ok(())
    }
}

/// The text of a cell, and whether the cell is a number. A formula has only the
/// value that is stored for it; a truth value and an error have no text.
fn text_of(value: &impl DataType) -> (String, bool) {
    if let Some(text) = value.get_string() {
        return (text.trim().to_string(), false);
    }
    if let Some(text) = value.get_datetime_iso() {
        return (iso_date_text(text), false);
    }
    if let Some(moment) = value.get_datetime() {
        return (moment_text(moment), false);
    }
    // The shortest text that gives the same number, without an exponent.
    let number = match (value.get_float(), value.get_int()) {
        (Some(number), _) => number.to_string(),
        (_, Some(number)) => number.to_string(),
        _ => return (String::new(), false),
    };
    (number, true)
}

/// The date of a cell, as a statement writes it: the time of day is dropped. A
/// time without a date, or a length of time, is told as such and not as a day
/// at the beginning of the count.
fn moment_text(moment: ExcelDateTime) -> String {
    let days = moment.as_f64();
    if moment.is_duration() || (0.0..1.0).contains(&days) {
        let minutes = (days * 24.0 * 60.0).round() as i64;
        return format!("{}:{:02}", minutes / 60, (minutes % 60).abs());
    }
    let (year, month, day, ..) = moment.to_ymd_hms_milli();
    date_text(&year.to_string(), &month.to_string(), &day.to_string())
}

/// `2026-03-05T10:00:00`, which a few programs write in the place of a number.
fn iso_date_text(text: &str) -> String {
    let date = text.trim().split('T').next().unwrap_or_default();
    match date.split('-').collect::<Vec<_>>()[..] {
        [year, month, day] => date_text(year, month, day),
        _ => date.to_string(),
    }
}

fn date_text(year: &str, month: &str, day: &str) -> String {
    format!("{day:0>2}-{month:0>2}-{year:0>4}")
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::testing::workbooks::{archive, sheet_of, sheet_xml, Cell, Workbook as Book};

    fn read_with(limits: StatementLimits, file: &[u8]) -> Lines {
        let workbook = Workbook::Xlsx;
        SpreadsheetReader::new(workbook, limits).read_lines(file)
    }

    fn read(book: &Book) -> Lines {
        read_with(StatementLimits::default(), &book.bytes())
    }

    /// The cells of the only row of a workbook, and which of them are numbers.
    fn row(cells: &[Cell]) -> (Vec<String>, Vec<usize>) {
        let mut lines = read(&Book::of(&[cells])).unwrap();
        let line = lines.remove(0);
        (line.fields, line.numbers)
    }

    // S-002/AC-1 (reading)
    #[test]
    fn s002_ac1_every_kind_of_cell_becomes_text() {
        let (fields, numbers) = row(&[
            Cell::Text("  CAFÉ & \"BAR\"  "),
            Cell::Number("-12.34"),
            Cell::Date("46086"),
            Cell::Missing,
            Cell::Truth(true),
            Cell::Error("#REF!"),
            Cell::Number("1500"),
            Cell::IsoDate("2026-03-05T10:00:00"),
        ]);
        let expected = [
            "CAFÉ & \"BAR\"",
            "-12.34",
            "05-03-2026",
            "",
            "",
            "",
            "1500",
            "05-03-2026",
        ];
        assert_eq!(fields, expected);
        assert_eq!(numbers, [1, 6]);
    }

    #[test]
    fn a_number_is_its_shortest_text_without_an_exponent() {
        for (stored, expected) in [
            ("-1.234E3", "-1234"),
            ("0.1", "0.1"),
            ("12.340000000000002", "12.340000000000002"),
            ("1E-7", "0.0000001"),
            ("123456789012", "123456789012"),
            ("1e300", &format!("1{}", "0".repeat(300))),
        ] {
            assert_eq!(row(&[Cell::Number(stored)]).0, [expected], "{stored}");
        }
    }

    // SP-005/TC-12 (reading)
    #[test]
    fn sp005_tc12_a_date_is_the_day_that_excel_shows_in_both_counts() {
        for (days, from_1900, from_1904) in [
            ("46086", "05-03-2026", "06-03-2030"),
            ("46086.999988", "05-03-2026", "06-03-2030"),
            ("44624", "04-03-2022", "05-03-2026"),
            // The days around a leap day and around a new year.
            ("45350", "28-02-2024", "29-02-2028"),
            ("45351", "29-02-2024", "01-03-2028"),
            ("45352", "01-03-2024", "02-03-2028"),
            ("46022", "31-12-2025", "01-01-2030"),
            ("46023", "01-01-2026", "02-01-2030"),
        ] {
            let book = Book::of(&[&[Cell::Date(days)]]);
            let fields = |book: &Book| read(book).unwrap().remove(0).fields;
            assert_eq!(fields(&book), [from_1900], "{days}");
            assert_eq!(fields(&book.counting_from_1904()), [from_1904], "{days}");
        }
    }

    #[test]
    fn a_time_or_a_length_of_time_is_no_date_and_no_number() {
        let (fields, numbers) = row(&[
            Cell::Date("0.4375"),
            Cell::Duration("1.5"),
            Cell::Duration("-0.5"),
            Cell::Date("0"),
        ]);
        assert_eq!(fields, ["10:30", "36:00", "-12:00", "0:00"]);
        assert!(numbers.is_empty());
    }

    // S-002/AC-9 (reading)
    #[test]
    fn s002_ac9_a_formula_is_the_value_stored_for_it_or_nothing() {
        let (fields, numbers) = row(&[
            Cell::Formula("SUM(A1:A2)", Some("-5.5")),
            Cell::Formula("HYPERLINK(\"http://127.0.0.1\")", None),
            Cell::TextFormula("CONCAT(\"a\")", "LOJA"),
            Cell::Text("=1+1"),
            Cell::Text("@x"),
        ]);
        assert_eq!(fields, ["-5.5", "", "LOJA", "=1+1", "@x"]);
        assert_eq!(numbers, [0]);
    }

    #[test]
    fn lines_have_the_number_that_excel_shows_and_no_empty_cells_at_the_end() {
        let rows: [&[Cell]; 5] = [
            &[],
            &[
                Cell::Missing,
                Cell::Text("a"),
                Cell::Text(" "),
                Cell::OnlyFormat,
            ],
            &[Cell::OnlyFormat],
            &[],
            &[Cell::Text("b"), Cell::Truth(false)],
        ];
        let lines = read(&Book::of(&rows)).unwrap();
        let lines: Vec<_> = lines
            .into_iter()
            .map(|one| (one.number, one.fields))
            .collect();
        let expected = [
            (2, vec![String::new(), "a".to_string()]),
            (5, vec!["b".to_string()]),
        ];
        assert_eq!(lines, expected);
        // Rows and cells that do not say where they are come one after another.
        let xml = sheet_of("<row><c><v>1</v></c><c><v>2</v></c></row><row><c><v>3</v></c></row>");
        let lines = read(&Book::default().sheet("a", "visible", &xml)).unwrap();
        let lines: Vec<_> = lines
            .iter()
            .map(|one| (one.number, one.fields.join(";")))
            .collect();
        assert_eq!(lines, [(1, "1;2".into()), (2, "3".into())]);
    }

    // Only the first cell of merged ones has the value: the others are empty and
    // their rows are refused with a reason, not filled in by guessing.
    #[test]
    fn merged_cells_have_their_value_once() {
        let rows = sheet_xml(
            1,
            &[
                &[Cell::Text("a"), Cell::Text("b")],
                &[Cell::OnlyFormat, Cell::Text("c")],
            ],
        );
        let merged = "</sheetData><mergeCells count=\"1\"><mergeCell ref=\"A1:A2\"/></mergeCells>";
        let xml = rows.replace("</sheetData>", merged);
        let lines = read(&Book::default().sheet("a", "visible", &xml)).unwrap();
        assert_eq!(lines[1].fields, ["", "c"]);
    }

    #[test]
    fn the_first_visible_worksheet_is_read() {
        let of = |text| sheet_xml(1, &[&[Cell::Text(text)]]);
        let hidden =
            Book::default()
                .sheet("a", "hidden", &of("A"))
                .sheet("b", "veryHidden", &of("B"));
        assert_eq!(
            read(&hidden).err(),
            Some(StatementUnreadable::NoVisibleSheet)
        );
        let visible = hidden
            .sheet("c", "visible", &of("C"))
            .sheet("d", "visible", &of("D"));
        assert_eq!(read(&visible).unwrap()[0].fields, ["C"]);
        // The library would find the hidden one.
        let same_name =
            Book::default()
                .sheet("a", "hidden", &of("A"))
                .sheet("a", "visible", &of("B"));
        assert_eq!(
            read(&same_name).err(),
            Some(StatementUnreadable::WorkbookUnreadable)
        );
    }

    fn sheet_of_file(reader: &SpreadsheetReader, file: &[u8]) -> (String, u32) {
        assert_eq!(reader.sheet(), None, "nothing was read");
        reader.read_lines(file).unwrap();
        let sheet = reader.sheet().unwrap();
        (sheet.name, sheet.unread_count)
    }

    // QA of cycle 10, finding 5
    #[test]
    fn qa5_the_other_sheets_with_content_are_counted() {
        let of = |text| sheet_xml(1, &[&[Cell::Text(text)]]);
        let nothing = [Cell::OnlyFormat, Cell::Text(" "), Cell::Truth(true)];
        let limits = StatementLimits::default();
        let read = |book: &Book| {
            let reader = SpreadsheetReader::new(Workbook::Xlsx, limits);
            sheet_of_file(&reader, &book.bytes())
        };
        let one = Book::default().sheet("Março", "visible", &of("A"));
        assert_eq!(read(&one), ("Março".into(), 0));
        // As Excel makes them, one with only formats, and one that is hidden.
        let empty = one
            .sheet("Folha2", "visible", &sheet_of(""))
            .sheet("Folha3", "visible", &sheet_xml(1, &[&nothing]))
            .sheet("Escondida", "hidden", &of("B"));
        assert_eq!(read(&empty), ("Março".into(), 0));
        let others =
            empty
                .sheet("Abril", "visible", &of("C"))
                .sheet("Maio", "visible", "<worksheet/>");
        assert_eq!(read(&others), ("Março".into(), 2), "one nobody can read");
        let long = Book::default().sheet(&"a".repeat(5_000), "visible", &of("A"));
        assert_eq!(read(&long).0.len(), 100);
    }

    #[test]
    fn qa5_the_sheets_of_an_old_workbook_are_counted_too() {
        let limits = StatementLimits {
            cells: 100_000_000,
            lines: 65_536,
            fields: 256,
            ..StatementLimits::default()
        };
        for (name, expected) in [
            ("synthetic-formulas.xls", ("Movimentos", 0)),
            ("synthetic-far-cells.xls", ("Um", 1)),
        ] {
            let reader = SpreadsheetReader::new(Workbook::Xls, limits);
            let (sheet, count) = sheet_of_file(&reader, &xls(name));
            assert_eq!((sheet.as_str(), count), expected);
        }
    }

    // SP-005, Behavior 2
    #[test]
    fn a_sheet_over_a_limit_is_refused_as_its_cells_are_read() {
        let limits = StatementLimits {
            lines: 3,
            fields: 4,
            characters: 5,
            ..StatementLimits::default()
        };
        let read = |rows: &str| {
            let book = Book::default().sheet("a", "visible", &sheet_of(rows));
            read_with(limits, &book.bytes()).map(|lines| lines.len())
        };
        let cell =
            |at: &str, text: &str| format!("<row><c r=\"{at}\" t=\"str\"><v>{text}</v></c></row>");
        assert_eq!(read(&cell("D3", "ááááá")), Ok(1));
        assert_eq!(
            read(&cell("A4", "a")),
            Err(StatementUnreadable::TooManyLines)
        );
        assert_eq!(
            read(&cell("E1", "a")),
            Err(StatementUnreadable::TooManyFields)
        );
        assert_eq!(
            read(&cell("A1", "áááááá")),
            Err(StatementUnreadable::FieldTooLong)
        );
        // Only a format, at the last cell that Excel has.
        assert_eq!(read("<row><c r=\"XFD1048576\" s=\"1\"/></row>"), Ok(0));
        assert_eq!(
            read(&cell("XFD1048576", "a")),
            Err(StatementUnreadable::TooManyLines)
        );
    }

    // One text of the file in many cells is many texts in memory.
    #[test]
    fn a_text_repeated_past_the_limit_of_content_is_refused() {
        let shared = format!("<sst><si><t>{}</t></si></sst>", "a".repeat(1_000));
        let rows: String = (1..=20)
            .map(|row| format!("<row><c r=\"A{row}\" t=\"s\"><v>0</v></c></row>"))
            .collect();
        let book = Book::default()
            .sheet("a", "visible", &sheet_of(&rows))
            .part("xl/sharedStrings.xml", shared);
        let with = |uncompressed_bytes| {
            let limits = StatementLimits {
                uncompressed_bytes,
                ..StatementLimits::default()
            };
            read_with(limits, &book.bytes()).map(|lines| lines.len())
        };
        assert_eq!(with(20_000), Ok(20));
        assert_eq!(with(19_999), Err(StatementUnreadable::TooMuchContent));
    }

    #[test]
    fn a_cell_written_twice_or_with_a_control_character_is_refused() {
        for rows in [
            "<row><c r=\"A1\"><v>1</v></c><c r=\"A1\"><v>2</v></c></row>",
            "<row><c r=\"B1\"><v>1</v></c><c r=\"A1\"><v>2</v></c></row>",
            "<row r=\"2\"><c r=\"A2\"><v>1</v></c></row><row r=\"1\"><c r=\"A1\"><v>2</v></c></row>",
            "<row><c r=\"A1\" t=\"str\"><v>a\u{1}b</v></c></row>",
        ] {
            let found = read(&Book::default().sheet("a", "visible", &sheet_of(rows)));
            assert!(found.is_err(), "{rows}");
        }
    }

    #[test]
    fn an_archive_with_too_many_entries_or_too_much_content_is_refused() {
        let book = Book::of(&[&[Cell::Text("a")]]).part("other", vec![0; 200_000]);
        let file = book.bytes();
        assert!(file.len() < 5_000, "it is small in the file");
        let with = |archive_entries, uncompressed_bytes| {
            let limits = StatementLimits {
                archive_entries,
                uncompressed_bytes,
                ..StatementLimits::default()
            };
            read_with(limits, &file).map(|lines| lines.len())
        };
        assert_eq!(with(6, 300_000), Ok(1));
        assert_eq!(with(5, 300_000), Err(StatementUnreadable::TooManyEntries));
        assert_eq!(with(6, 200_000), Err(StatementUnreadable::TooMuchContent));
    }

    // 20 million empty formats, in 143 kB, took 2.9 GB of memory.
    #[test]
    fn the_formats_of_the_cells_have_a_limit_of_their_own() {
        let styles = format!(
            "<styleSheet><cellXfs>{}</cellXfs></styleSheet>",
            "<xf/>".repeat(100)
        );
        let size = styles.len();
        for name in ["xl/styles.xml", "xl/Styles.xml", "xl\\STYLES.XML"] {
            let book = Book::of(&[&[Cell::Text("a")]]).part(name, styles.clone());
            let with = |styles_bytes| {
                let limits = StatementLimits {
                    styles_bytes,
                    ..StatementLimits::default()
                };
                read_with(limits, &book.bytes()).map(|lines| lines.len())
            };
            assert_eq!(with(size.max(1_000)), Ok(1), "{name}");
            assert_eq!(
                with(size - 1),
                Err(StatementUnreadable::TooMuchContent),
                "{name}"
            );
        }
    }

    /// Refused before the library reads it, which would copy the long text once
    /// for each item.
    fn refused_when_measured(book: &Book) -> Option<StatementUnreadable> {
        let limits = StatementLimits::default();
        let deadline = Deadline(Instant::now() + limits.reading_time);
        measure_archive(&book.bytes(), &limits, deadline).err()
    }

    fn with_styles(fonts: &str, formats: &str, count: usize) -> Book {
        let cell_formats = r#"<xf numFmtId="200" fontId="0"/>"#.repeat(count);
        let styles = format!(
            "<styleSheet><numFmts>{formats}</numFmts><fonts>{fonts}</fonts>\
             <cellXfs>{cell_formats}</cellXfs></styleSheet>"
        );
        Book::of(&[&[Cell::Text("a")]]).part("xl/styles.xml", styles)
    }

    // C27: 3 kB in the file ended the program at a limit of 4 GB.
    #[test]
    fn c27_a_long_name_that_the_library_copies_for_each_format_is_refused() {
        let long = "a".repeat(400_000);
        let too_much = Some(StatementUnreadable::TooMuchContent);
        for (open, close) in [("\"", "\""), ("'", "'"), ("\">", "\""), ("\"<!--", "\"")] {
            let font = format!("<font><name val={open}{long}{close}/></font>");
            let code = format!("<numFmt numFmtId=\"200\" formatCode={open}{long}{close}/>");
            for book in [with_styles(&font, "", 6_000), with_styles("", &code, 6_000)] {
                assert!(book.bytes().len() < 6_000, "it is small in the file");
                assert_eq!(refused_when_measured(&book), too_much, "{open}");
            }
        }
        // A quote in the name of an attribute: what is outside of the quotes for
        // the end of the tag is a value for the library.
        let odd = format!("<font><name a\"=\"{long}\" b=\"\"/></font>");
        assert_eq!(refused_when_measured(&with_styles(&odd, "", 1)), too_much);
    }

    #[test]
    fn c27_no_more_formats_than_excel_has() {
        let formats = |count| refused_when_measured(&with_styles("", "", count));
        assert_eq!(formats(65_490), None);
        assert_eq!(formats(65_491), Some(StatementUnreadable::TooMuchContent));
        // The ones of the styles come before, and are not copied.
        let named = "<xf/>".repeat(65_490);
        let styles = format!(
            "<x:styleSheet><x:cellStyleXfs>{named}</x:cellStyleXfs><x:cellXfs>{named}</x:cellXfs>\
             </x:styleSheet>"
        );
        let book = Book::of(&[&[Cell::Text("a")]]).part("xl/styles.xml", styles.clone());
        assert_eq!(refused_when_measured(&book), None);
        let one_more = styles.replace("</x:cellXfs>", "<x:xf></x:cellXfs><x:xf/>");
        let book = Book::of(&[&[Cell::Text("a")]]).part("xl/styles.xml", one_more);
        assert_eq!(
            refused_when_measured(&book),
            Some(StatementUnreadable::TooMuchContent)
        );
    }

    #[test]
    fn c27_the_path_of_a_sheet_and_the_number_of_sheets_have_a_limit() {
        let too_much = Some(StatementUnreadable::TooMuchContent);
        let long = "a".repeat(400_000);
        let relation = format!("<Relationships><Relationship Id=\"r\" Target=\"{long}\"/>");
        let path = Book::default().part("xl/_rels/workbook.xml.rels", relation);
        assert_eq!(refused_when_measured(&path), too_much);
        // Whatever the name of the part, which the file chooses.
        for name in ["xl/workbook.xml", "xl/other.png"] {
            let with = |count: usize| {
                let sheets = "<x:sheet name=\"a\"/>".repeat(count);
                let book = Book::default().part(name, format!("<workbook>{sheets}"));
                refused_when_measured(&book)
            };
            assert_eq!(with(1_000), None, "{name}");
            assert_eq!(with(1_001), too_much, "{name}");
        }
    }

    // What the library could cut in another place than `Tags` is refused.
    #[test]
    fn c27_styles_that_can_be_cut_in_two_ways_are_refused() {
        for odd in ["<!DOCTYPE a>", "<?>", "</a b=\">\">", "<!x>"] {
            let found = refused_when_measured(&with_styles(odd, "", 1));
            assert_eq!(
                found,
                Some(StatementUnreadable::WorkbookUnreadable),
                "{odd}"
            );
        }
        let long = "x".repeat(5_000);
        for good in [
            "<!--LONG<a b=\"--><b/>",
            "<![CDATA[LONG\"<a ]]>",
            "<?a \"LONG?>",
            "LONG",
        ] {
            let good = good.replace("LONG", &long);
            assert_eq!(refused_when_measured(&with_styles(&good, "", 1)), None);
        }
        // As Excel writes the longest code of a format, 255 quotes.
        let code = format!(
            "<numFmt numFmtId=\"200\" formatCode=\"{}\"/>",
            "&quot;".repeat(255)
        );
        assert_eq!(refused_when_measured(&with_styles("", &code, 1)), None);
    }

    #[test]
    fn an_archive_that_is_no_workbook_is_told_apart_from_a_damaged_one() {
        let part = |name: &str, text: &str| (name.to_string(), text.as_bytes().to_vec());
        let read = |file: &[u8]| read_with(StatementLimits::default(), file).err();
        let not_a_workbook = Some(StatementUnreadable::NotAWorkbook);
        assert_eq!(read(b"PK\x03\x04rest"), not_a_workbook);
        assert_eq!(read(&archive(&[])), not_a_workbook);
        // The binary workbook of Excel, and the files of Word and LibreOffice.
        for name in ["xl/workbook.bin", "word/document.xml", "content.xml"] {
            assert_eq!(
                read(&archive(&[part(name, "<a/>")])),
                not_a_workbook,
                "{name}"
            );
        }
        let unreadable = Some(StatementUnreadable::WorkbookUnreadable);
        assert_eq!(
            read(&archive(&[part("xl/workbook.xml", "<a/>")])),
            unreadable
        );
        let mut damaged = Book::of(&[&[Cell::Text("a")]]).bytes();
        damaged[60] ^= 0xFF;
        assert_eq!(read(&damaged), unreadable);
    }

    // SP-005, Behavior 2: the test does not wait for the limit.
    #[test]
    fn a_reading_past_the_limit_of_time_is_refused() {
        let limits = StatementLimits {
            reading_time: Duration::ZERO,
            ..StatementLimits::default()
        };
        let file = Book::of(&[&[Cell::Text("a")]]).bytes();
        assert_eq!(
            read_with(limits, &file).err(),
            Some(StatementUnreadable::TooSlow)
        );
        // Also when the library does not come back.
        let limits = StatementLimits {
            reading_time: Duration::from_millis(1),
            ..limits
        };
        let (_waiting, never) = mpsc::channel::<()>();
        let found = within(limits, move |_| {
            let _ = never.recv();
            Err(StatementUnreadable::Empty)
        });
        assert_eq!(found.err(), Some(StatementUnreadable::TooSlow));
    }

    #[test]
    fn a_panic_of_the_library_is_an_answer() {
        let found = within(StatementLimits::default(), |_| panic!("a provoked panic"));
        assert_eq!(found.err(), Some(StatementUnreadable::ReaderPanicked));
    }

    // Architecture 5.1: without unwinding, a panic ends the program.
    #[test]
    fn the_release_profile_unwinds() {
        let manifest = include_str!("../../../Cargo.toml");
        let release = manifest.split("[profile.release]").nth(1).unwrap();
        let release = release.split("\n[").next().unwrap();
        assert!(release.contains("\npanic = \"unwind\""));
    }

    fn xls(name: &str) -> Vec<u8> {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/");
        std::fs::read(format!("{folder}{name}")).unwrap()
    }

    fn read_old(limits: StatementLimits, file: &[u8]) -> Lines {
        let workbook = Workbook::Xls;
        SpreadsheetReader::new(workbook, limits).read_lines(file)
    }

    fn replace(file: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
        let at = file.windows(from.len()).position(|one| one == from);
        let at = at.expect("the bytes to replace");
        [&file[..at], to, &file[at + from.len()..]].concat()
    }

    // S-002/AC-1 (reading)
    #[test]
    fn s002_ac1_an_old_workbook_is_read_as_a_new_one() {
        let file = xls("synthetic-statement.xls");
        let lines = read_old(StatementLimits::default(), &file).unwrap();
        let numbers: Vec<_> = lines.iter().map(|line| line.number).collect();
        assert_eq!(numbers, [1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 13]);
        let expected = ["04-03-2026", "ORDENADO INVENTADO", "1234.56", "1045.1"];
        assert_eq!(lines[6].fields, expected);
        assert_eq!(lines[6].numbers, [2, 3]);

        // SP-005/TC-12: the record that says where the dates count from.
        let from_1904 = replace(&file, &[0x22, 0, 2, 0, 0, 0], &[0x22, 0, 2, 0, 1, 0]);
        let lines = read_old(StatementLimits::default(), &from_1904).unwrap();
        assert_eq!(lines[6].fields[0], "05-03-2030");
    }

    #[test]
    fn an_old_workbook_keeps_the_places_of_its_cells() {
        let file = xls("synthetic-away.xls");
        let lines = read_old(StatementLimits::default(), &file).unwrap();
        let found: Vec<_> = lines
            .iter()
            .map(|line| (line.number, line.fields.join("|"), line.numbers.clone()))
            .collect();
        let expected = [(3, "|a|b".into(), vec![]), (5, "||1.5".into(), vec![2])];
        assert_eq!(found, expected);
    }

    // S-002/AC-9 (reading)
    #[test]
    fn s002_ac9_formulas_of_an_old_workbook_and_a_hidden_first_sheet() {
        let read = |file: &[u8]| -> Vec<_> {
            let lines = read_old(StatementLimits::default(), file).unwrap();
            lines.iter().map(|line| line.fields.join("|")).collect()
        };
        let file = xls("synthetic-formulas.xls");
        let expected = [
            "Data|Descrição|Montante",
            "05-03-2026|LOJA|-2.5",
            "04-03-2026|0|-1",
            "03-03-2026|ERRO",
        ];
        assert_eq!(read(&file), expected);

        // The text that a formula gives is in the record after it.
        let at_b3 = [2, 0, 1, 0, 22, 0];
        let told_to_follow = [&at_b3[..], &[0, 0, 0, 0, 0, 0, 0xFF, 0xFF]].concat();
        let without = replace(&file, &[&at_b3[..], &[0; 8]].concat(), &told_to_follow);
        assert_eq!(read(&without)[2], "04-03-2026||-1");
        let amount = [0x7E, 2, 10, 0, 2, 0, 2, 0, 23, 0, 0xFE, 0xFF, 0xFF, 0xFF];
        let text = [&[7, 2, 10, 0, 7, 0, 0], &b"CAFESUL"[..]].concat();
        let with = replace(&without, &amount, &text);
        assert_eq!(read(&with)[2], "04-03-2026|CAFESUL");
    }

    // SP-005/TC-1 (reading)
    #[test]
    fn sp005_tc1_an_old_workbook_over_a_limit_or_damaged_is_refused() {
        let read = |file: &[u8]| read_old(StatementLimits::default(), file).err();
        let far = xls("synthetic-far-cells.xls");
        assert_eq!(read(&far), Some(StatementUnreadable::TooManyCells));
        let limits = StatementLimits {
            cells: 100_000_000,
            ..StatementLimits::default()
        };
        let found = read_old(limits, &far).err();
        assert_eq!(found, Some(StatementUnreadable::TooManyLines));

        let good = xls("synthetic-statement.xls");
        // More merged ranges than the record holds: the library panics.
        let calculation = [0x10, 0, 8, 0, 0x2D, 0x43, 0x1C, 0xEB];
        let merged = [0xE5, 0, 8, 0, 0x2D, 0x43, 0x1C, 0xEB];
        let panics = replace(&good, &calculation, &merged);
        assert_eq!(read(&panics), Some(StatementUnreadable::ReaderPanicked));

        assert_eq!(read(&good[..600]), Some(StatementUnreadable::NotAWorkbook));
        // An old file of another program, or a workbook with a password.
        let name: Vec<u8> = "Workbook"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let other: Vec<u8> = "WordDocu"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let document = replace(&good, &name, &other);
        assert_eq!(read(&document), Some(StatementUnreadable::NotAWorkbook));
    }
}
