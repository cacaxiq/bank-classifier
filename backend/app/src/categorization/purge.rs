//! What the deletion of all data removes from Categorization.

use bank_classifier_core::categorization::{CategorizationPurge, LoadStartingData, StartAgain};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::OwnerId;

use super::starting_data::EmbeddedStartingData;
use crate::platform::application::Application;
use crate::platform::store::{failure, UnitOfWork};

impl CategorizationPurge for UnitOfWork<'_> {
    fn remove_categories_and_rules(&self, owner: &OwnerId) -> Result<(), StoreFailure> {
        // The rules refer to the categories.
        for sql in [
            "DELETE FROM rules WHERE owner_id = ?1",
            "DELETE FROM categories WHERE owner_id = ?1",
        ] {
            self.connection()
                .execute(sql, [owner.as_str()])
                .map_err(failure)?;
        }
        Ok(())
    }
}

/// Forgets the owner and gives them the starting data of this version.
pub fn start_again<'a>(application: &'a Application, unit: &'a UnitOfWork<'a>) -> StartAgain<'a> {
    StartAgain {
        records: unit,
        starting_data: LoadStartingData {
            categories: unit,
            rules: unit,
            source: &EmbeddedStartingData,
            current_owner: &application.current_owner,
            clock: &application.clock,
            ids: &application.ids,
        },
    }
}
