//! What a statement file is, by its first bytes and never by its name (SP-005,
//! Behavior 1), and the reader for it.

use bank_classifier_core::importing::{Lines, SheetRead, StatementReader, StatementUnreadable};

use super::csv_reader::CsvReader;
use super::spreadsheet_reader::{SpreadsheetReader, Workbook};
use crate::platform::settings::StatementLimits;

/// Of an archive: with entries, without any, and in parts.
const ZIP_SIGNATURES: [&[u8]; 3] = [b"PK\x03\x04", b"PK\x05\x06", b"PK\x07\x08"];
/// Of the files of the Office programs until 2003.
const OLD_OFFICE_SIGNATURE: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementKind {
    Csv,
    Workbook(Workbook),
}

impl StatementKind {
    pub fn of(file: &[u8]) -> Self {
        if file.starts_with(OLD_OFFICE_SIGNATURE) {
            StatementKind::Workbook(Workbook::Xls)
        } else if ZIP_SIGNATURES.iter().any(|zip| file.starts_with(zip)) {
            StatementKind::Workbook(Workbook::Xlsx)
        } else {
            StatementKind::Csv
        }
    }
}

/// The reader for this file.
pub fn reader_of(file: &[u8], limits: StatementLimits) -> FileReader {
    match StatementKind::of(file) {
        StatementKind::Csv => FileReader::Csv(CsvReader { limits }),
        StatementKind::Workbook(workbook) => {
            FileReader::Spreadsheet(SpreadsheetReader::new(workbook, limits))
        }
    }
}

pub enum FileReader {
    Csv(CsvReader),
    Spreadsheet(SpreadsheetReader),
}

impl StatementReader for FileReader {
    fn read<'a>(
        &'a self,
        file: &'a [u8],
    ) -> Result<Box<dyn Iterator<Item = Lines> + 'a>, StatementUnreadable> {
        match self {
            FileReader::Csv(reader) => reader.read(file),
            FileReader::Spreadsheet(reader) => reader.read(file),
        }
    }

    fn sheet(&self) -> Option<SheetRead> {
        match self {
            FileReader::Csv(reader) => reader.sheet(),
            FileReader::Spreadsheet(reader) => reader.sheet(),
        }
    }
}
