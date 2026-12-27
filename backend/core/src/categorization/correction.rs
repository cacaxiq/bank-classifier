//! Correcting a category and teaching a rule (SP-006).

use std::collections::HashMap;

use thiserror::Error;

use super::assignment::{
    AssignedTransaction, AssignmentRepository, AssignmentSource, CategoryAssignment,
    TransactionLookup,
};
use super::matching::RuleMatcher;
use super::reevaluation::{Breakdown, Example, Reevaluation};
use super::rule::{Rule, RuleDirection, RuleOrigin, RuleSummary};
use super::rule_text::{rule_text_of, RuleText, RuleTextInvalid};
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::{Clock, CurrentOwner, IdGenerator, StoreFailure};
use crate::shared::{normalize, OwnerId};

/// What a rule would match, take and leave with older rules. What was set by
/// hand is not counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RulePreview {
    /// `applies_count` and all that is held back.
    pub match_count: u32,
    pub applies_count: u32,
    /// The oldest rule first.
    pub held_back: Vec<HeldBack>,
    /// Some of the different descriptions the rule would take.
    pub examples: Vec<Example>,
}

/// The matching transactions that one older rule decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBack {
    pub rule_id: String,
    pub text: String,
    pub category_id: String,
    pub category_name: String,
    pub transaction_count: u32,
}

/// The rule offered after a correction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleProposal {
    /// It can be too short for a rule; the preview is then empty.
    pub text: String,
    pub direction: RuleDirection,
    pub preview: RulePreview,
}

/// Says what a rule would do. Changes nothing.
pub struct PreviewRule<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

impl PreviewRule<'_> {
    /// `category_id` is the category of the rule, when it is already known.
    /// With `rule_id` it is a change of that rule, at its age and without its
    /// stored text; otherwise the newest rule.
    pub fn run(
        &self,
        text: &RuleText,
        direction: RuleDirection,
        category_id: Option<&str>,
        rule_id: Option<&str>,
    ) -> Result<RulePreview, RuleRefused> {
        let owner = self.current_owner.current_owner();
        // The oldest first.
        let mut older = self.rules.list(&owner)?;
        if let Some(rule_id) = rule_id {
            let position = older.iter().position(|rule| rule.id == rule_id);
            older.truncate(position.ok_or(RuleRefused::RuleUnknown)?);
        }
        if let Some(category_id) = category_id {
            let uncategorized = self.categories.uncategorized_id(&owner)?;
            category_of_rule(&self.categories.names(&owner)?, &uncategorized, category_id)?;
        }
        Ok(self.among(older, text, direction)?)
    }

    /// `older` are the rules that can hold it back.
    fn among(
        &self,
        older: Vec<Rule>,
        text: &RuleText,
        direction: RuleDirection,
    ) -> Result<RulePreview, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let matched = matching(
            self.transactions,
            self.assignments,
            &owner,
            text.normalized(),
            direction,
        )?;
        let older = RuleMatcher::new(older);
        let uncategorized = self.categories.uncategorized_id(&owner)?;
        let breakdown = Breakdown::of(&matched, &older, &uncategorized);
        Ok(RulePreview {
            match_count: breakdown.match_count(),
            applies_count: breakdown.applies_count,
            held_back: held_back(&breakdown, &self.categories.names(&owner)?)?,
            examples: breakdown.examples,
        })
    }
}

/// Why there can be no such rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleRefused {
    #[error("the owner has no such rule")]
    RuleUnknown,
    #[error(transparent)]
    TextInvalid(#[from] RuleTextInvalid),
    #[error("the owner has no such category")]
    CategoryUnknown,
    /// It would keep every later rule from what it matches.
    #[error("no rule gives the uncategorized category")]
    CategoryUncategorized,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

/// The name of a category a rule can give.
pub(super) fn category_of_rule(
    names: &HashMap<String, String>,
    uncategorized: &str,
    category_id: &str,
) -> Result<String, RuleRefused> {
    if category_id == uncategorized {
        return Err(RuleRefused::CategoryUncategorized);
    }
    let name = names.get(category_id).cloned();
    name.ok_or(RuleRefused::CategoryUnknown)
}

/// Gives a transaction the category the person chose. From then on no rule
/// changes it. The uncategorized category gives it back to the rules created
/// or changed later instead; none is evaluated now, or the one the person
/// disagreed with would put its category back (ADR 0017).
pub struct CorrectCategory<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CorrectCategoryError {
    #[error("the owner has no such transaction")]
    TransactionUnknown,
    #[error("the owner has no such category")]
    CategoryUnknown,
    #[error(transparent)]
    Store(#[from] StoreFailure),
}

impl CorrectCategory<'_> {
    /// The rule to offer; none when the person took the category away.
    pub fn run(
        &self,
        transaction_id: &str,
        category_id: &str,
    ) -> Result<Option<RuleProposal>, CorrectCategoryError> {
        let owner = self.current_owner.current_owner();
        let transaction = self
            .transactions
            .find(&owner, &[transaction_id.to_string()])?
            .pop()
            .ok_or(CorrectCategoryError::TransactionUnknown)?;
        if !self.categories.names(&owner)?.contains_key(category_id) {
            return Err(CorrectCategoryError::CategoryUnknown);
        }
        let is_taken_away = self.categories.uncategorized_id(&owner)? == category_id;
        self.assignments.replace(&[CategoryAssignment {
            transaction_id: transaction_id.to_string(),
            category_id: category_id.to_string(),
            source: match is_taken_away {
                true => AssignmentSource::Default,
                false => AssignmentSource::Manual,
            },
        }])?;
        if is_taken_away {
            return Ok(None);
        }
        let text = rule_text_of(&transaction.description);
        let direction = transaction.direction.into();
        let preview = match RuleText::new(&text) {
            Ok(text) => PreviewRule {
                categories: self.categories,
                rules: self.rules,
                transactions: self.transactions,
                assignments: self.assignments,
                current_owner: self.current_owner,
            }
            .among(self.rules.list(&owner)?, &text, direction)?,
            // The person is asked for another text.
            Err(_) => RulePreview::default(),
        };
        Ok(Some(RuleProposal {
            text,
            direction,
            preview,
        }))
    }
}

/// Creates a rule, the newest of the owner, and evaluates again what it
/// matches. Runs in one unit of work.
pub struct CreateRule<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdGenerator,
}

/// What the person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRule {
    pub text: RuleText,
    pub direction: RuleDirection,
    pub category_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOutcome {
    pub rule: RuleSummary,
    /// The transactions that are of another category than before.
    pub changed_count: u32,
    /// The oldest rule first.
    pub held_back: Vec<HeldBack>,
}

impl CreateRule<'_> {
    pub fn run(&self, new: &NewRule) -> Result<RuleOutcome, RuleRefused> {
        let owner = self.current_owner.current_owner();
        let names = self.categories.names(&owner)?;
        let uncategorized = self.categories.uncategorized_id(&owner)?;
        let category_name = category_of_rule(&names, &uncategorized, &new.category_id)?;
        let mut rules = self.rules.list(&owner)?;
        let rule = Rule {
            id: self.ids.new_id(),
            owner: owner.clone(),
            text: new.text.as_str().to_string(),
            direction: new.direction,
            category_id: new.category_id.clone(),
            origin: RuleOrigin::Own,
            sequence: next_sequence(&rules),
            created_at: self.clock.now(),
        };
        self.rules.insert(&rule)?;

        let matched = matched(self.transactions, self.assignments, &owner, &rule)?;
        let older = RuleMatcher::new(rules.clone());
        let breakdown = Breakdown::of(&matched, &older, &uncategorized);
        rules.push(rule.clone());
        let after = Reevaluation::of(&matched, &RuleMatcher::new(rules), &uncategorized);
        self.assignments.replace(&after.assignments)?;
        Ok(RuleOutcome {
            rule: RuleSummary {
                rule,
                category_name,
                decided_count: breakdown.applies_count,
            },
            changed_count: after.changed_count,
            held_back: held_back(&breakdown, &names)?,
        })
    }
}

/// The highest plus one: a new rule is the newest.
fn next_sequence(rules: &[Rule]) -> u32 {
    let highest = rules.iter().map(|rule| rule.sequence).max();
    highest.unwrap_or(0) + 1
}

/// The transactions a rule matches, with what they have now.
pub(super) fn matched(
    transactions: &dyn TransactionLookup,
    assignments: &dyn AssignmentRepository,
    owner: &OwnerId,
    rule: &Rule,
) -> Result<Vec<AssignedTransaction>, StoreFailure> {
    let text = normalize(&rule.text);
    matching(transactions, assignments, owner, &text, rule.direction)
}

fn matching(
    transactions: &dyn TransactionLookup,
    assignments: &dyn AssignmentRepository,
    owner: &OwnerId,
    normalized_text: &str,
    direction: RuleDirection,
) -> Result<Vec<AssignedTransaction>, StoreFailure> {
    let mut found = transactions.containing(owner, normalized_text)?;
    found.retain(|transaction| direction.fits(transaction.direction));
    assignments.current(found)
}

pub(super) fn held_back(
    breakdown: &Breakdown<'_>,
    category_names: &HashMap<String, String>,
) -> Result<Vec<HeldBack>, StoreFailure> {
    breakdown
        .held_back
        .iter()
        .map(|(rule, transaction_count)| {
            Ok(HeldBack {
                rule_id: rule.id.clone(),
                text: rule.text.clone(),
                category_id: rule.category_id.clone(),
                // The store keeps no rule without its category.
                category_name: category_names
                    .get(&rule.category_id)
                    .cloned()
                    .ok_or(StoreFailure::Failed)?,
                transaction_count: *transaction_count,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;

    #[test]
    fn a_new_rule_comes_after_the_highest_sequence() {
        let rule = |sequence| Rule {
            id: String::new(),
            owner: OwnerId::new("owner"),
            text: "loja".into(),
            direction: RuleDirection::Both,
            category_id: String::new(),
            origin: RuleOrigin::Own,
            sequence,
            created_at: OffsetDateTime::UNIX_EPOCH,
        };
        assert_eq!(next_sequence(&[]), 1);
        // Whatever the order, and not the first that is free.
        assert_eq!(next_sequence(&[rule(7), rule(2)]), 8);
    }
}
