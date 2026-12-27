//! Which categories have the payments of a card (SP-021, Behavior 2).

use std::collections::{HashMap, HashSet};

use super::category::CategoryKind;
use super::rule::RuleOrigin;
use super::starting_data::StartingData;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::StoreFailure;
use crate::shared::{normalize, OwnerId};

/// A category that has payments of a card, alone or with other transfers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPaymentCategory {
    pub category_id: String,
    /// Normalized: a description of a payment has one of them. Nothing when all
    /// that is in the category is a payment.
    pub texts: Option<Vec<String>>,
}

impl CardPaymentCategory {
    /// Whether a movement of the category, with this description, is a payment
    /// of a card and not another transfer.
    pub fn is_payment(&self, description: &str) -> bool {
        self.texts.as_ref().is_none_or(|texts| {
            let description = normalize(description);
            texts.iter().any(|text| description.contains(text))
        })
    }
}

/// What Categorization tells the other contexts about the payments of a card.
pub trait CardPaymentCategories {
    /// The categories that have them now.
    fn card_payment_categories(
        &self,
        owner: &OwnerId,
    ) -> Result<Vec<CardPaymentCategory>, StoreFailure>;
}

/// Finds them by the starting name; and by the starting rules, so that a new
/// name changes nothing and a rule that points at another category is followed.
/// A category that only the rules tell can have other transfers since before,
/// so there their texts tell the payments. Only categories of internal
/// transfers: in another kind a payment counts.
pub struct FindCardPaymentCategories<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub data: StartingData,
    /// How the starting data names the category.
    pub category_key: &'a str,
}

impl CardPaymentCategories for FindCardPaymentCategories<'_> {
    fn card_payment_categories(
        &self,
        owner: &OwnerId,
    ) -> Result<Vec<CardPaymentCategory>, StoreFailure> {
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
        let mut pointed_at: HashMap<String, Vec<String>> = HashMap::new();
        for rule in self.rules.list(owner)? {
            let text = normalize(&rule.text);
            if rule.origin == RuleOrigin::Starting && texts.contains(&text) {
                pointed_at.entry(rule.category_id).or_default().push(text);
            }
        }
        let categories = self.categories.list(owner)?.into_iter();
        Ok(categories
            .filter(|category| category.kind == CategoryKind::InternalTransfer)
            .filter_map(|category| {
                let texts = if names.contains(&normalize(&category.name)) {
                    None
                } else {
                    Some(pointed_at.remove(&category.id)?)
                };
                Some(CardPaymentCategory {
                    category_id: category.id,
                    texts,
                })
            })
            .collect())
    }
}
