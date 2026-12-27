//! The transactions of a set, such as a group, that a rule made from it leaves
//! out (SP-009, Behavior 5).

use super::assignment::{
    AssignedTransaction, AssignmentRepository, AssignmentSource, TransactionLookup,
};
use super::matching::RuleMatcher;
use super::rule::RuleDirection;
use super::rule_text::RuleText;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::{CurrentOwner, StoreFailure};

/// Counts them. Changes nothing.
pub struct CountLeftOut<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl CountLeftOut<'_> {
    /// By a rule that does not exist yet, or by `rule_id` as it would be. As
    /// in the preview, an older rule keeps what it matches.
    pub fn before(
        &self,
        transaction_ids: &[String],
        text: &RuleText,
        direction: RuleDirection,
        rule_id: Option<&str>,
    ) -> Result<u32, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let uncategorized = self.categories.uncategorized_id(&owner)?;
        // The oldest first.
        let mut older = self.rules.list(&owner)?;
        if let Some(position) = older.iter().position(|rule| Some(&*rule.id) == rule_id) {
            older.truncate(position);
        }
        let older = RuleMatcher::new(older);
        self.count(transaction_ids, |one| {
            let is_protected =
                one.source == AssignmentSource::Manual && one.category_id != uncategorized;
            let description = &one.text.normalized_description;
            !is_protected
                && direction.fits(one.text.direction)
                && description.contains(text.normalized())
                && older.deciding(description, one.text.direction).is_none()
        })
    }

    /// By a rule that was applied.
    pub fn after(&self, transaction_ids: &[String], rule_id: &str) -> Result<u32, StoreFailure> {
        self.count(
            transaction_ids,
            |one| matches!(&one.source, AssignmentSource::Rule { rule_id: by } if by == rule_id),
        )
    }

    fn count(
        &self,
        transaction_ids: &[String],
        is_taken: impl Fn(&AssignedTransaction) -> bool,
    ) -> Result<u32, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let found = self.transactions.find(&owner, transaction_ids)?;
        let all = self.assignments.current(found)?;
        let left_out = all.iter().filter(|one| !is_taken(one)).count();
        // No more than the transactions of the owner.
        Ok(u32::try_from(left_out).unwrap_or(u32::MAX))
    }
}
