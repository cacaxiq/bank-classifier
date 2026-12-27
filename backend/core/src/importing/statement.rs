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
}

/// Turns the bytes of a statement file into lines of text fields; one adapter
/// per file format. Lines without content are left out. A field is inert text,
/// whatever character it starts with.
pub trait StatementReader {
    fn read(&self, file: &[u8]) -> Result<Vec<StatementLine>, StatementUnreadable>;
}

/// Why a file cannot be read as a statement. A closed set: the message of the
/// library that failed may quote the file, so it stops at the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StatementUnreadable {
    #[error("the file is empty")]
    Empty,
    #[error("the file is a spreadsheet or an archive")]
    Spreadsheet,
    #[error("the file is not text")]
    NotText,
    #[error("the file has too many lines")]
    TooManyLines,
    #[error("a line has too many fields")]
    TooManyFields,
    #[error("a field is too long")]
    FieldTooLong,
    #[error("a line cannot be cut into fields")]
    LineUnreadable,
    #[error("no line looks like the header of a table")]
    TableNotFound,
    #[error("the table has no row")]
    NoDataRow,
}
