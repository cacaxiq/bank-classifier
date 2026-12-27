//! Creating, changing and deleting a category (SP-008).

use thiserror::Error;

use super::assignment::{AssignmentRepository, KeptSources};
use super::category::{Category, CategoryChange, CategoryInvalid, CategorySummary, NewCategory};
use super::rule::RuleSummary;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::{CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::{OwnerId, Page};

/// Why a category stays as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CategoryRefused {
    #[error("the owner has no such category")]
    CategoryUnknown,
    #[error("the owner has a category with this name")]
    NameTaken,
    #[error("the uncategorized category keeps its kind and is not deleted")]
    Protected,
    #[error("the transactions need another category of the owner")]
    ReceiverInvalid,
    #[error(transparent)]
    Invalid(#[from] CategoryInvalid),
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

/// Creates a category, without transactions or rules.
pub struct CreateCategory<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub current_owner: &'a dyn CurrentOwner,
    pub ids: &'a dyn IdGenerator,
}

impl CreateCategory<'_> {
    pub fn run(&self, new: NewCategory) -> Result<CategorySummary, CategoryRefused> {
        let owner = self.current_owner.current_owner();
        let category = new.into_category(self.ids.new_id(), owner.clone());
        if has_name(self.categories, &owner, &category)? {
            return Err(CategoryRefused::NameTaken);
        }
        self.categories.insert(&category)?;
        find(self.categories, &owner, &category.id)
    }
}

/// Changes a category. Its transactions and its rules refer to it by identity,
/// so they stay with it and nothing else is written.
pub struct ChangeCategory<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ChangeCategory<'_> {
    pub fn run(
        &self,
        category_id: &str,
        change: CategoryChange,
    ) -> Result<CategorySummary, CategoryRefused> {
        let owner = self.current_owner.current_owner();
        let current = find(self.categories, &owner, category_id)?;
        if current.kind.is_system() && change.has_kind() {
            return Err(CategoryRefused::Protected);
        }
        let category = change.apply(current, owner.clone())?;
        if has_name(self.categories, &owner, &category)? {
            return Err(CategoryRefused::NameTaken);
        }
        self.categories.update(&category)?;
        find(self.categories, &owner, category_id)
    }
}

/// Deletes a category. All its transactions go to another one and so do its
/// rules, unless the person wants them deleted. No rule is evaluated: those
/// that move keep their age, so what they decide stays. Runs in one unit of
/// work.
pub struct DeleteCategory<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

/// What becomes of the rules of a category that is deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesOfDeleted {
    /// To the receiving category; deleted when that is the uncategorized one,
    /// which no rule gives.
    Move,
    Delete,
}

/// What the deletion of a category did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryDeletion {
    pub moved_transactions: u32,
    pub moved_rules: u32,
    /// As they were, the oldest first.
    pub deleted_rules: Vec<RuleSummary>,
}

impl DeleteCategory<'_> {
    pub fn run(
        &self,
        category_id: &str,
        receiver_id: &str,
        rules: RulesOfDeleted,
    ) -> Result<CategoryDeletion, CategoryRefused> {
        let owner = self.current_owner.current_owner();
        let category = find(self.categories, &owner, category_id)?;
        if category.kind.is_system() {
            return Err(CategoryRefused::Protected);
        }
        let receiver = self.categories.find(&owner, receiver_id)?;
        let receiver = receiver
            .filter(|receiver| receiver.id != category.id)
            .ok_or(CategoryRefused::ReceiverInvalid)?;
        let kept = match rules {
            // Set by hand protects a category, never the lack of one
            // (ADR 0017).
            _ if receiver.kind.is_system() => KeptSources::None,
            RulesOfDeleted::Move => KeptSources::All,
            RulesOfDeleted::Delete => KeptSources::ByHand,
        };
        let (mut moved_rules, mut deleted_rules) = (0, Vec::new());
        if kept == KeptSources::All {
            moved_rules = self.rules.move_all(&owner, &category.id, &receiver.id)?;
        } else {
            let every_rule = Page {
                limit: u32::MAX,
                offset: 0,
            };
            // As they are before anything moves.
            let of_category = self.rules.page(&owner, Some(&category.id), every_rule)?;
            deleted_rules = of_category.items;
        }
        // First: the store keeps no assignment that names a rule or a category
        // it has not.
        let moved_transactions = self
            .assignments
            .move_all(&category.id, &receiver.id, kept)?;
        for summary in &deleted_rules {
            self.rules.delete(&owner, &summary.rule.id)?;
        }
        self.categories.delete(&owner, &category.id)?;
        Ok(CategoryDeletion {
            moved_transactions,
            moved_rules,
            deleted_rules,
        })
    }
}

fn find(
    categories: &dyn CategoryRepository,
    owner: &OwnerId,
    id: &str,
) -> Result<CategorySummary, CategoryRefused> {
    let found = categories.find(owner, id)?;
    found.ok_or(CategoryRefused::CategoryUnknown)
}

/// Whether another category of the owner has the name of this one.
fn has_name(
    categories: &dyn CategoryRepository,
    owner: &OwnerId,
    category: &Category,
) -> Result<bool, StoreFailure> {
    let with_name = categories.id_of_name(owner, &category.name)?;
    Ok(with_name.is_some_and(|id| id != category.id))
}
