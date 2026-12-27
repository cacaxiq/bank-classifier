use thiserror::Error;
use time::OffsetDateTime;

use super::account::{Account, AccountName, AccountNameInvalid, AccountSummary, AccountType};
use super::column_names::ColumnNames;
use super::mapping::ColumnMapping;
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::OwnerId;

/// The accounts kept in the store. Every method sees one owner only.
pub trait AccountRepository {
    fn is_name_taken(&self, owner: &OwnerId, name: &AccountName) -> Result<bool, StoreFailure>;
    fn insert(&self, account: &Account) -> Result<(), StoreFailure>;
    /// The name of the account, or nothing when the owner has no such account.
    fn find_name(&self, owner: &OwnerId, id: &str) -> Result<Option<String>, StoreFailure>;
    /// How the files of the account are read, or nothing when the owner has no
    /// such account.
    fn find_reading(
        &self,
        owner: &OwnerId,
        id: &str,
    ) -> Result<Option<AccountReading>, StoreFailure>;
    /// Replaces the mapping of the account as a whole. The same choice of
    /// columns and sign keeps the instant since when it is remembered.
    fn remember_mapping(
        &self,
        owner: &OwnerId,
        account_id: &str,
        mapping: &ColumnMapping,
        now: OffsetDateTime,
    ) -> Result<(), StoreFailure>;
    fn forget_mapping(&self, owner: &OwnerId, account_id: &str) -> Result<(), StoreFailure>;
    /// Forgets the mappings that no import left was read with: those of an
    /// account without an import since they are remembered.
    fn forget_unused_mappings(&self, owner: &OwnerId) -> Result<(), StoreFailure>;
    /// Removes an account with its mapping, its imports, their transactions and
    /// the assignments of these, for good. How many transactions it had;
    /// nothing when the owner has no such account.
    fn delete(&self, owner: &OwnerId, id: &str) -> Result<Option<u32>, StoreFailure>;
    /// By name.
    fn list(&self, owner: &OwnerId) -> Result<Vec<AccountSummary>, StoreFailure>;
}

/// Creates an account entry. Runs in one unit of work.
pub struct CreateAccount<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub current_owner: &'a dyn CurrentOwner,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdGenerator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CreateAccountError {
    #[error(transparent)]
    NameInvalid(#[from] AccountNameInvalid),
    #[error("the owner has an account with this name")]
    NameTaken,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

impl CreateAccount<'_> {
    pub fn run(
        &self,
        name: &str,
        account_type: AccountType,
    ) -> Result<AccountSummary, CreateAccountError> {
        let name = AccountName::new(name)?;
        let owner = self.current_owner.current_owner();
        if self.accounts.is_name_taken(&owner, &name)? {
            return Err(CreateAccountError::NameTaken);
        }
        let account = Account {
            id: self.ids.new_id(),
            owner,
            name,
            account_type,
            created_at: self.clock.now(),
        };
        self.accounts.insert(&account)?;
        Ok(AccountSummary {
            id: account.id,
            name: account.name.as_str().to_string(),
            account_type,
            has_mapping: false,
            transaction_count: 0,
            movement_dates: None,
        })
    }
}

/// The accounts of the current owner.
pub struct ListAccounts<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListAccounts<'_> {
    pub fn run(&self) -> Result<Vec<AccountSummary>, StoreFailure> {
        self.accounts.list(&self.current_owner.current_owner())
    }
}

/// Removes an account of the current owner and everything in it. Runs in one
/// unit of work.
pub struct DeleteAccount<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl DeleteAccount<'_> {
    /// How many transactions were removed; nothing when there is no such
    /// account.
    pub fn run(&self, account_id: &str) -> Result<Option<u32>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        self.accounts.delete(&owner, account_id)
    }
}

/// What reading a statement file takes from its account.
pub struct AccountReading {
    pub account_type: AccountType,
    /// The one in the store.
    pub mapping: Option<ColumnMapping>,
}

impl AccountReading {
    /// The mapping of the account, unless it is of the kind that is not
    /// remembered.
    pub(super) fn remembered(&self, names: &ColumnNames) -> Option<&ColumnMapping> {
        self.mapping
            .as_ref()
            .filter(|mapping| mapping.has_only_real_names(names))
    }
}

/// How the files of an account of the current owner are read, if it exists.
pub struct FindAccount<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl FindAccount<'_> {
    pub fn run(&self, id: &str) -> Result<Option<AccountReading>, StoreFailure> {
        self.accounts
            .find_reading(&self.current_owner.current_owner(), id)
    }
}
