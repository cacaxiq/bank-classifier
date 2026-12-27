use thiserror::Error;

use super::account::{Account, AccountName, AccountNameInvalid, AccountSummary, AccountType};
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::OwnerId;

/// The accounts kept in the store. Every method sees one owner only.
pub trait AccountRepository {
    fn is_name_taken(&self, owner: &OwnerId, name: &AccountName) -> Result<bool, StoreFailure>;
    fn insert(&self, account: &Account) -> Result<(), StoreFailure>;
    /// The name of the account, or nothing when the owner has no such account.
    fn find_name(&self, owner: &OwnerId, id: &str) -> Result<Option<String>, StoreFailure>;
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

/// The name of an account of the current owner, if it exists.
pub struct FindAccount<'a> {
    pub accounts: &'a dyn AccountRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl FindAccount<'_> {
    pub fn run(&self, id: &str) -> Result<Option<String>, StoreFailure> {
        self.accounts
            .find_name(&self.current_owner.current_owner(), id)
    }
}
