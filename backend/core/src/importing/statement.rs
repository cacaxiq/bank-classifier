use thiserror::Error;

/// One line of a statement file that has content, cut into trimmed fields.
///
/// It may hold the account number or a balance: only the function that finds
/// the table sees the lines outside it (SP-003, Behavior 7a).
#[derive(Clone, PartialEq, Eq)]
pub struct StatementLine {
    /// The line number a text editor shows, blank lines included.
    pub number: u32,
    pub fields: Vec<String>,
    /// The positions of the fields that the file keeps as numbers and not as
    /// text, as a spreadsheet does. Their text has a decimal point and no
    /// thousands separator, whatever the convention of the texts of the file.
    pub numbers: Vec<usize>,
    /// What separates the fields in a text; nothing in a spreadsheet, whose cells
    /// no character inside a value can move.
    pub separator: Option<char>,
}

/// The sheet of a spreadsheet that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetRead {
    /// Without the characters that show nothing.
    pub name: String,
    /// The other sheets that are visible and have content.
    pub unread_count: u32,
}

/// The lines of a file, or why they cannot be read.
pub type Lines = Result<Vec<StatementLine>, StatementUnreadable>;

/// Turns the bytes of a statement file into lines of text fields; one adapter
/// per file format. Lines without content are left out. A field is inert text,
/// whatever character it starts with.
pub trait StatementReader {
    /// The ways the file can be cut into fields, in order of preference: a text
    /// has one for each separator, a spreadsheet has one only. Each is read when
    /// it is asked for.
    fn read<'a>(
        &'a self,
        file: &'a [u8],
    ) -> Result<Box<dyn Iterator<Item = Lines> + 'a>, StatementUnreadable>;

    /// The sheet that the lines came from, once they were read; nothing for a
    /// file without sheets.
    fn sheet(&self) -> Option<SheetRead> {
        None
    }
}

/// Why a file cannot be read as a statement. A closed set: the message of the
/// library that failed may quote the file, so it stops at the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StatementUnreadable {
    #[error("the file is empty")]
    Empty,
    #[error("the file has the form of a spreadsheet and is not one that is read")]
    NotAWorkbook,
    #[error("the file is not text")]
    NotText,
    #[error("the text is a web page or XML")]
    Markup,
    #[error("the file has too many lines")]
    TooManyLines,
    #[error("a line has too many fields")]
    TooManyFields,
    #[error("a field is too long")]
    FieldTooLong,
    #[error("a line cannot be cut into fields")]
    LineUnreadable,
    #[error("the archive has too many entries")]
    TooManyEntries,
    #[error("the content is too large once decompressed")]
    TooMuchContent,
    #[error("the sheets have too many cells")]
    TooManyCells,
    #[error("the workbook is damaged or protected")]
    WorkbookUnreadable,
    #[error("the workbook has no worksheet that is visible")]
    NoVisibleSheet,
    #[error("reading took too long")]
    TooSlow,
    #[error("the library that reads the file panicked")]
    ReaderPanicked,
    #[error("no line looks like the header of a table")]
    TableNotFound,
    #[error("the first movement has no line above it with the names of the columns")]
    HeaderMissing,
    #[error("the table has no row")]
    NoDataRow,
}
