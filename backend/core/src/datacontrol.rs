//! Data control: one application service that asks each context to forget its
//! owner (architecture 1.2). It owns no data.

use crate::categorization::LoadStartingDataError;
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::OwnerId;

/// Importing, asked to forget an owner: accounts, with their mappings,
/// imports, transactions and what hangs from them.
pub trait PurgeAccounts {
    /// How many transactions were removed.
    fn purge(&self, owner: &OwnerId) -> Result<u32, StoreFailure>;
}

/// Categorization, asked to forget an owner and to start again: categories and
/// rules, and then those of the installed version.
pub trait PurgeCategories {
    fn purge_and_start_again(&self, owner: &OwnerId) -> Result<(), LoadStartingDataError>;
}

/// Removes everything of the current owner and leaves what a first start
/// finds. Runs in one unit of work: all of it or nothing.
pub struct DeleteAllData<'a> {
    pub accounts: &'a dyn PurgeAccounts,
    pub categories: &'a dyn PurgeCategories,
    pub current_owner: &'a dyn CurrentOwner,
}

impl DeleteAllData<'_> {
    /// How many transactions were removed.
    pub fn run(&self) -> Result<u32, LoadStartingDataError> {
        let owner = self.current_owner.current_owner();
        // The transactions first: they refer to the categories and the rules.
        let removed = self.accounts.purge(&owner)?;
        self.categories.purge_and_start_again(&owner)?;
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    struct Contexts {
        asked: RefCell<Vec<(&'static str, String)>>,
        accounts: Result<u32, StoreFailure>,
        categories: Result<(), StoreFailure>,
    }

    impl Contexts {
        fn note(&self, name: &'static str, owner: &OwnerId) {
            let asked = (name, owner.as_str().to_string());
            self.asked.borrow_mut().push(asked);
        }

        fn delete(&self) -> Result<u32, LoadStartingDataError> {
            DeleteAllData {
                accounts: self,
                categories: self,
                current_owner: self,
            }
            .run()
        }
    }

    impl PurgeAccounts for Contexts {
        fn purge(&self, owner: &OwnerId) -> Result<u32, StoreFailure> {
            self.note("accounts", owner);
            self.accounts
        }
    }

    impl PurgeCategories for Contexts {
        fn purge_and_start_again(&self, owner: &OwnerId) -> Result<(), LoadStartingDataError> {
            self.note("categories", owner);
            Ok(self.categories?)
        }
    }

    impl CurrentOwner for Contexts {
        fn current_owner(&self) -> OwnerId {
            OwnerId::new("marta")
        }
    }

    // SP-014, "Tests": the purge order.
    #[test]
    fn sp014_the_transactions_go_before_what_they_refer_to() {
        let mut contexts = Contexts {
            asked: RefCell::default(),
            accounts: Ok(7),
            categories: Ok(()),
        };
        assert_eq!(contexts.delete().ok(), Some(7));
        let both = [("accounts", "marta"), ("categories", "marta")];
        let asked = |contexts: &Contexts| -> Vec<(&'static str, String)> { contexts.asked.take() };
        assert_eq!(
            asked(&contexts),
            both.map(|(name, owner)| (name, owner.to_string()))
        );

        contexts.categories = Err(StoreFailure::Failed);
        assert!(contexts.delete().is_err());
        contexts.asked.take();
        contexts.accounts = Err(StoreFailure::Unavailable);
        assert!(contexts.delete().is_err());
        assert_eq!(asked(&contexts).len(), 1, "stopped at the first failure");
    }
}
