//! Which categories have the payments of a card (SP-019, Behavior 7).

use std::collections::HashSet;

use super::category::CategoryKind;
use super::rule::RuleOrigin;
use super::starting_data::StartingData;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::StoreFailure;
use crate::shared::{normalize, OwnerId};

/// What Categorization tells the other contexts about the payments of a card.
pub trait CardPaymentCategories {
    /// The identifiers of the categories that have them now.
    fn card_payment_categories(&self, owner: &OwnerId) -> Result<Vec<String>, StoreFailure>;
}

/// Finds them by the starting rules, so that a new name changes nothing and a
/// rule that points at another category is followed; and by the starting name.
/// Only categories of internal transfers: in another kind a payment counts.
pub struct FindCardPaymentCategories<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub data: StartingData,
    /// How the starting data names the category.
    pub category_key: &'a str,
}

impl CardPaymentCategories for FindCardPaymentCategories<'_> {
    fn card_payment_categories(&self, owner: &OwnerId) -> Result<Vec<String>, StoreFailure> {
        let starting_rules = self.data.rules.iter();
        let texts: HashSet<_> = starting_rules
            .filter(|rule| rule.category_key == self.category_key)
            .map(|rule| normalize(&rule.text))
            .collect();
        let starting_categories = self.data.categories.iter();
        let names: HashSet<_> = starting_categories
            .filter(|category| category.key == self.category_key)
            .map(|category| normalize(&category.name))
            .collect();
        let pointed_at: HashSet<_> = self
            .rules
            .list(owner)?
            .into_iter()
            .filter(|rule| rule.origin == RuleOrigin::Starting)
            .filter(|rule| texts.contains(&normalize(&rule.text)))
            .map(|rule| rule.category_id)
            .collect();
        let categories = self.categories.list(owner)?.into_iter();
        Ok(categories
            .filter(|category| category.kind == CategoryKind::InternalTransfer)
            .filter(|category| {
                pointed_at.contains(&category.id) || names.contains(&normalize(&category.name))
            })
            .map(|category| category.id)
            .collect())
    }
}
