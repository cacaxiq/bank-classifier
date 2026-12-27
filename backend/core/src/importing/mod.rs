//! Importing: accounts and the statement files read into them.

mod account;
mod duplicates;
mod file_name;
mod import;
mod mapping;
mod money_in;
mod row;
mod statement;
mod statement_file;
mod table;
mod use_cases;

pub use account::{Account, AccountName, AccountNameInvalid, AccountSummary, AccountType};
pub use duplicates::MovementKey;
pub use file_name::clean_file_name;
pub use import::{
    DeleteImport, Import, ImportPage, ImportRepository, ImportStatementFile,
    ImportStatementFileError, ListImports, StoredImport, Transaction,
};
pub use mapping::ColumnMapping;
pub use row::{RejectReason, StatementRow};
pub use statement::{StatementLine, StatementReader, StatementUnreadable};
pub use statement_file::{
    InterpretedRow, PreviewStatementFile, ReadStatement, ReadStatementFile, RejectedRow,
    StatementPreview, StatementRefused,
};
pub use table::{ColumnNameSource, ColumnNames};
pub use use_cases::{
    AccountRepository, CreateAccount, CreateAccountError, FindAccount, ListAccounts,
};
