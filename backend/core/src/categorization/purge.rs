//! Forgetting an owner (SP-014, Behavior 3).

use super::use_cases::{LoadStartingData, LoadStartingDataError};
use crate::datacontrol::PurgeCategories;
use crate::ports::StoreFailure;
use crate::shared::OwnerId;

/// The records of Categorization, for the one deletion that spares nothing.
pub trait CategorizationPurge {
    /// Removes every category and rule of the owner, the uncategorized one
    /// too. No transaction may refer to them any more.
    fn remove_categories_and_rules(&self, owner: &OwnerId) -> Result<(), StoreFailure>;
}

/// The only way an owner who has categories receives the starting data of the
/// installed version.
pub struct StartAgain<'a> {
    pub records: &'a dyn CategorizationPurge,
    pub starting_data: LoadStartingData<'a>,
}

impl PurgeCategories for StartAgain<'_> {
    fn purge_and_start_again(&self, owner: &OwnerId) -> Result<(), LoadStartingDataError> {
        self.records.remove_categories_and_rules(owner)?;
        self.starting_data.run()
    }
}
