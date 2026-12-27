use std::collections::HashMap;

use thiserror::Error;

use super::category::{Category, CategorySummary};
use super::rule::{Rule, RuleOrigin, RulePage};
use super::starting_data::{StartingDataFlaw, StartingDataSource};
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::{OwnerId, Page};

/// The categories kept in the store. Every method sees one owner only.
pub trait CategoryRepository {
    fn has_any(&self, owner: &OwnerId) -> Result<bool, StoreFailure>;
    fn insert(&self, category: &Category) -> Result<(), StoreFailure>;
    /// Writes the name, the kind and the mark.
    fn update(&self, category: &Category) -> Result<(), StoreFailure>;
    /// For a category without transactions and without rules.
    fn delete(&self, owner: &OwnerId, id: &str) -> Result<(), StoreFailure>;
    fn find(&self, owner: &OwnerId, id: &str) -> Result<Option<CategorySummary>, StoreFailure>;
    /// The category with this name, compared normalized.
    fn id_of_name(&self, owner: &OwnerId, name: &str) -> Result<Option<String>, StoreFailure>;
    /// The one category of what nothing categorizes; every owner has it.
    fn uncategorized_id(&self, owner: &OwnerId) -> Result<String, StoreFailure>;
    /// By name.
    fn list(&self, owner: &OwnerId) -> Result<Vec<CategorySummary>, StoreFailure>;
    /// The name of each category, by its id.
    fn names(&self, owner: &OwnerId) -> Result<HashMap<String, String>, StoreFailure>;
}

/// The rules kept in the store. Every rule carries its owner.
pub trait RuleRepository {
    fn insert(&self, rule: &Rule) -> Result<(), StoreFailure>;
    /// The oldest first.
    fn list(&self, owner: &OwnerId) -> Result<Vec<Rule>, StoreFailure>;
    /// Writes the text, the direction and the category; the age stays.
    fn update(&self, rule: &Rule) -> Result<(), StoreFailure>;
    /// For a rule that decides no transaction.
    fn delete(&self, owner: &OwnerId, id: &str) -> Result<(), StoreFailure>;
    /// Every rule that gives one category gives another from now on, at the
    /// age it has; how many.
    fn move_all(
        &self,
        owner: &OwnerId,
        from_category: &str,
        to_category: &str,
    ) -> Result<u32, StoreFailure>;
    /// The oldest first; with a category, only the rules that give it.
    fn page(
        &self,
        owner: &OwnerId,
        category_id: Option<&str>,
        page: Page,
    ) -> Result<RulePage, StoreFailure>;
}

/// The categories of the current owner.
pub struct ListCategories<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListCategories<'_> {
    pub fn run(&self) -> Result<Vec<CategorySummary>, StoreFailure> {
        self.categories.list(&self.current_owner.current_owner())
    }
}

/// The rules of the current owner, the oldest first: the order in which they
/// win.
pub struct ListRules<'a> {
    pub rules: &'a dyn RuleRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListRules<'_> {
    pub fn run(&self, category_id: Option<&str>, page: Page) -> Result<RulePage, StoreFailure> {
        let owner = self.current_owner.current_owner();
        self.rules.page(&owner, category_id, page)
    }
}

/// Copies the starting data to an owner who has no category at all. Runs in
/// one unit of work; an owner who has categories is never touched.
pub struct LoadStartingData<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub source: &'a dyn StartingDataSource,
    pub current_owner: &'a dyn CurrentOwner,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdGenerator,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LoadStartingDataError {
    #[error(transparent)]
    Data(#[from] StartingDataFlaw),
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

impl LoadStartingData<'_> {
    pub fn run(&self) -> Result<(), LoadStartingDataError> {
        let owner = self.current_owner.current_owner();
        if self.categories.has_any(&owner)? {
            return Ok(());
        }
        let data = self.source.read()?;
        data.check()?;

        let mut ids_by_key = HashMap::new();
        for starting in data.categories {
            let category = Category {
                id: self.ids.new_id(),
                owner: owner.clone(),
                name: starting.name,
                kind: starting.kind,
                fixed_commitment: starting.fixed_commitment,
            };
            self.categories.insert(&category)?;
            ids_by_key.insert(starting.key, category.id);
        }
        let created_at = self.clock.now();
        for (sequence, starting) in (1..).zip(data.rules) {
            let category_id = ids_by_key.get(&starting.category_key).cloned().ok_or(
                StartingDataFlaw::CategoryUnknown {
                    text: starting.text.clone(),
                    category_key: starting.category_key,
                },
            )?;
            self.rules.insert(&Rule {
                id: self.ids.new_id(),
                owner: owner.clone(),
                text: starting.text,
                direction: starting.direction,
                category_id,
                origin: RuleOrigin::Starting,
                sequence,
                created_at,
            })?;
        }
        Ok(())
    }
}
