//! Importing: accounts and the statement files read into them.

mod account;
mod column_names;
mod cut_values;
mod duplicates;
mod elsewhere;
mod file_name;
mod import;
mod mapping;
mod money_in;
mod row;
mod separation;
mod statement;
mod statement_file;
mod table;
mod use_cases;

pub use account::{Account, AccountName, AccountNameInvalid, AccountSummary, AccountType};
pub use column_names::{ColumnNameSource, ColumnNames};
pub use duplicates::MovementKey;
pub use elsewhere::{FindElsewhere, FoundElsewhere};
pub use file_name::clean_file_name;
pub use import::{
    DeleteImport, HeldByImport, Import, ImportPage, ImportRepository, ImportStatementFile,
    ImportStatementFileError, ListImports, StoredImport, Transaction,
};
pub use mapping::{AmountColumns, ColumnMapping, NotRemembered};
pub use row::{RejectReason, StatementRow};
pub use statement::{Lines, SheetRead, StatementLine, StatementReader, StatementUnreadable};
pub use statement_file::{
    InterpretedRow, PreviewStatementFile, ReadStatement, ReadStatementFile, RejectedRow,
    StatementPreview, StatementRefused,
};
pub use table::HeaderCandidate;
pub use use_cases::{
    AccountReading, AccountRepository, CreateAccount, CreateAccountError, DeleteAccount,
    FindAccount, ListAccounts,
};
