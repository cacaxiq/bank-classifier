//! Changing and deleting a rule (SP-010). What it had decided is evaluated
//! again with the other rules.

use std::collections::HashSet;

use super::assignment::{AssignmentRepository, TransactionLookup};
use super::correction::{
    category_of_rule, decided_by, held_back, matched, RuleOutcome, RuleRefused,
};
use super::matching::RuleMatcher;
use super::reevaluation::{Breakdown, LeftByHand, Reevaluation};
use super::rule::{RuleDirection, RuleSummary};
use super::rule_text::RuleText;
use super::use_cases::{CategoryRepository, RuleRepository};
use crate::ports::{CurrentOwner, StoreFailure};

/// Changes a rule, which keeps its age, and evaluates again what it decided
/// before and what it matches now. Runs in one unit of work.
pub struct ChangeRule<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

/// What the person asks for; what is absent stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleChange {
    pub text: Option<RuleText>,
    pub direction: Option<RuleDirection>,
    pub category_id: Option<String>,
}

impl ChangeRule<'_> {
    pub fn run(&self, rule_id: &str, change: RuleChange) -> Result<RuleOutcome, RuleRefused> {
        let owner = self.current_owner.current_owner();
        // The oldest first.
        let mut rules = self.rules.list(&owner)?;
        let position = rules.iter().position(|rule| rule.id == rule_id);
        let position = position.ok_or(RuleRefused::RuleUnknown)?;
        let mut rule = rules[position].clone();
        // Checked when it stays too: an earlier version kept texts that are
        // too short now, without their invisible characters.
        let text = match change.text {
            Some(text) => text,
            None => RuleText::new(&rule.text)?,
        };
        rule.text = text.as_str().to_string();
        if let Some(direction) = change.direction {
            rule.direction = direction;
        }
        if let Some(category_id) = change.category_id {
            rule.category_id = category_id;
        }
        let names = self.categories.names(&owner)?;
        let uncategorized = self.categories.uncategorized_id(&owner)?;
        let category_name = category_of_rule(&names, &uncategorized, &rule.category_id)?;
        self.rules.update(&rule)?;

        let decided = decided_by(self.transactions, self.assignments, &owner, rule_id)?;
        let mut affected = matched(self.transactions, self.assignments, &owner, &rule)?;
        let older = RuleMatcher::new(rules[..position].to_vec());
        let breakdown = Breakdown::of(&affected, &older, &uncategorized);
        let matched_ids: HashSet<_> = affected
            .iter()
            .map(|transaction| transaction.text.transaction_id.clone())
            .collect();
        affected.extend(
            decided
                .into_iter()
                .filter(|transaction| !matched_ids.contains(&transaction.text.transaction_id)),
        );
        let before = &rules[position];
        let matched_before = matched(self.transactions, self.assignments, &owner, before)?;
        let left_by_hand = LeftByHand::of(&matched_before, before, Some(&rule));
        rules[position] = rule.clone();
        let after = Reevaluation::of(&affected, &RuleMatcher::new(rules), &uncategorized);
        self.assignments.replace(&after.assignments)?;
        Ok(RuleOutcome {
            rule: RuleSummary {
                rule,
                category_name,
                decided_count: breakdown.applies_count,
            },
            changed_count: after.changed_count,
            held_back: held_back(&breakdown, &names)?,
            left_by_hand,
        })
    }
}

/// Deletes a rule and evaluates what it decided again with the others. Runs
/// in one unit of work.
pub struct DeleteRule<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub rules: &'a dyn RuleRepository,
    pub transactions: &'a dyn TransactionLookup,
    pub assignments: &'a dyn AssignmentRepository,
    pub current_owner: &'a dyn CurrentOwner,
}

/// What the deletion of a rule did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDeletion {
    /// The transactions that are of another category than before.
    pub changed_count: u32,
    /// Nothing when there are none.
    pub left_by_hand: Option<LeftByHand>,
}

impl DeleteRule<'_> {
    /// Nothing when the owner has no such rule.
    pub fn run(&self, rule_id: &str) -> Result<Option<RuleDeletion>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let mut rules = self.rules.list(&owner)?;
        let Some(position) = rules.iter().position(|rule| rule.id == rule_id) else {
            return Ok(None);
        };
        let deleted = rules.remove(position);
        let matched = matched(self.transactions, self.assignments, &owner, &deleted)?;
        let uncategorized = self.categories.uncategorized_id(&owner)?;
        let decided = decided_by(self.transactions, self.assignments, &owner, rule_id)?;
        let after = Reevaluation::of(&decided, &RuleMatcher::new(rules), &uncategorized);
        // First: the store keeps no assignment that names a rule it has not.
        self.assignments.replace(&after.assignments)?;
        self.rules.delete(&owner, rule_id)?;
        Ok(Some(RuleDeletion {
            changed_count: after.changed_count,
            left_by_hand: LeftByHand::of(&matched, &deleted, None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use time::OffsetDateTime;

    use super::super::assignment::{
        AssignedTransaction, AssignmentSource, CategoryAssignment, KeptSources, TransactionText,
    };
    use super::super::category::{Category, CategorySummary};
    use super::super::correction::PreviewRule;
    use super::super::rule::{Rule, RuleOrigin, RulePage};
    use super::super::rule_text::RuleTextInvalid;
    use super::*;
    use crate::shared::{normalize, Direction, OwnerId, Page};

    const NONE: &str = "none";

    /// Rules and transactions in memory. The id of a transaction is its
    /// description.
    struct Memory {
        rules: RefCell<Vec<Rule>>,
        assigned: RefCell<HashMap<String, CategoryAssignment>>,
    }

    impl Memory {
        /// Rules by age, each with its text, category and direction; the
        /// transactions are money out, as the rules leave them.
        fn new(rules: &[(&str, &str, RuleDirection)], descriptions: &[&str]) -> Self {
            let rules: Vec<_> = (1..)
                .zip(rules)
                .map(|(sequence, (text, category, direction))| Rule {
                    id: format!("rule {sequence}"),
                    owner: OwnerId::new("owner"),
                    text: text.to_string(),
                    direction: *direction,
                    category_id: category.to_string(),
                    origin: RuleOrigin::Own,
                    sequence,
                    created_at: OffsetDateTime::UNIX_EPOCH,
                })
                .collect();
            let matcher = RuleMatcher::new(rules.clone());
            let assigned = descriptions
                .iter()
                .map(|text| (text.to_string(), matcher.assign(&text_of(text), NONE)))
                .collect();
            Memory {
                rules: RefCell::new(rules),
                assigned: RefCell::new(assigned),
            }
        }

        fn change(&self, id: &str, change: RuleChange) -> Result<RuleOutcome, RuleRefused> {
            ChangeRule {
                categories: self,
                rules: self,
                transactions: self,
                assignments: self,
                current_owner: self,
            }
            .run(id, change)
        }

        fn delete(&self, id: &str) -> Option<u32> {
            DeleteRule {
                categories: self,
                rules: self,
                transactions: self,
                assignments: self,
                current_owner: self,
            }
            .run(id)
            .unwrap()
            .map(|deletion| deletion.changed_count)
        }

        /// What applies, and what each older rule holds back.
        fn preview(&self, text: &str, rule: Option<&str>) -> (u32, Vec<(String, u32)>) {
            let preview = PreviewRule {
                categories: self,
                rules: self,
                transactions: self,
                assignments: self,
                current_owner: self,
            }
            .run(&rule_text(text), RuleDirection::Both, None, rule)
            .unwrap();
            let held = preview.held_back.into_iter();
            let held = held.map(|one| (one.rule_id, one.transaction_count));
            (preview.applies_count, held.collect())
        }

        fn category(&self, description: &str) -> String {
            self.assigned.borrow()[description].category_id.clone()
        }
    }

    fn rule_text(text: &str) -> RuleText {
        RuleText::new(text).unwrap()
    }

    fn to_text(text: &str) -> RuleChange {
        RuleChange {
            text: Some(rule_text(text)),
            ..RuleChange::default()
        }
    }

    fn text_of(description: &str) -> TransactionText {
        TransactionText {
            transaction_id: description.into(),
            description: description.into(),
            normalized_description: normalize(description),
            direction: Direction::Out,
        }
    }

    impl CurrentOwner for Memory {
        fn current_owner(&self) -> OwnerId {
            OwnerId::new("owner")
        }
    }

    impl CategoryRepository for Memory {
        fn has_any(&self, _: &OwnerId) -> Result<bool, StoreFailure> {
            Ok(true)
        }
        fn insert(&self, _: &Category) -> Result<(), StoreFailure> {
            unreachable!()
        }
        fn update(&self, _: &Category) -> Result<(), StoreFailure> {
            unreachable!()
        }
        fn delete(&self, _: &OwnerId, _: &str) -> Result<(), StoreFailure> {
            unreachable!()
        }
        fn find(&self, _: &OwnerId, _: &str) -> Result<Option<CategorySummary>, StoreFailure> {
            unreachable!()
        }
        fn id_of_name(&self, _: &OwnerId, _: &str) -> Result<Option<String>, StoreFailure> {
            unreachable!()
        }
        fn uncategorized_id(&self, _: &OwnerId) -> Result<String, StoreFailure> {
            Ok(NONE.into())
        }
        fn list(&self, _: &OwnerId) -> Result<Vec<CategorySummary>, StoreFailure> {
            unreachable!()
        }
        fn names(&self, _: &OwnerId) -> Result<HashMap<String, String>, StoreFailure> {
            let ids = ["a", "b", "c", NONE];
            Ok(ids.map(|id| (id.into(), format!("name of {id}"))).into())
        }
    }

    impl RuleRepository for Memory {
        fn insert(&self, _: &Rule) -> Result<(), StoreFailure> {
            unreachable!()
        }
        fn list(&self, _: &OwnerId) -> Result<Vec<Rule>, StoreFailure> {
            Ok(self.rules.borrow().clone())
        }
        fn update(&self, rule: &Rule) -> Result<(), StoreFailure> {
            let mut rules = self.rules.borrow_mut();
            *rules.iter_mut().find(|one| one.id == rule.id).unwrap() = rule.clone();
            Ok(())
        }
        fn delete(&self, _: &OwnerId, id: &str) -> Result<(), StoreFailure> {
            // As the foreign key of the store.
            assert!(self.decided_by(id).unwrap().is_empty());
            self.rules.borrow_mut().retain(|rule| rule.id != id);
            Ok(())
        }
        fn move_all(&self, _: &OwnerId, _: &str, _: &str) -> Result<u32, StoreFailure> {
            unreachable!()
        }
        fn page(&self, _: &OwnerId, _: Option<&str>, _: Page) -> Result<RulePage, StoreFailure> {
            unreachable!()
        }
    }

    impl TransactionLookup for Memory {
        fn find(&self, _: &OwnerId, ids: &[String]) -> Result<Vec<TransactionText>, StoreFailure> {
            Ok(ids.iter().map(|id| text_of(id)).collect())
        }
        fn containing(
            &self,
            _: &OwnerId,
            text: &str,
        ) -> Result<Vec<TransactionText>, StoreFailure> {
            let assigned = self.assigned.borrow();
            let all = assigned.keys().map(|id| text_of(id));
            Ok(all
                .filter(|one| one.normalized_description.contains(text))
                .collect())
        }
    }

    impl AssignmentRepository for Memory {
        fn assign_missing(&self, _: &[CategoryAssignment]) -> Result<(), StoreFailure> {
            unreachable!()
        }
        fn replace(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure> {
            let mut assigned = self.assigned.borrow_mut();
            for one in assignments {
                assigned.insert(one.transaction_id.clone(), one.clone());
            }
            Ok(())
        }
        fn current(
            &self,
            transactions: Vec<TransactionText>,
        ) -> Result<Vec<AssignedTransaction>, StoreFailure> {
            let assigned = self.assigned.borrow();
            let with_category = |text: TransactionText| {
                let CategoryAssignment {
                    category_id,
                    source,
                    ..
                } = assigned[&text.transaction_id].clone();
                AssignedTransaction {
                    text,
                    category_id,
                    source,
                }
            };
            Ok(transactions.into_iter().map(with_category).collect())
        }
        fn decided_by(&self, rule_id: &str) -> Result<Vec<String>, StoreFailure> {
            let names = |one: &CategoryAssignment| {
                one.source
                    == AssignmentSource::Rule {
                        rule_id: rule_id.into(),
                    }
            };
            let assigned = self.assigned.borrow();
            let found = assigned.values().filter(|one| names(one));
            Ok(found.map(|one| one.transaction_id.clone()).collect())
        }
        fn move_all(&self, _: &str, _: &str, _: KeptSources) -> Result<u32, StoreFailure> {
            unreachable!()
        }
    }

    use RuleDirection::{Both, In};

    fn three_rules() -> Memory {
        Memory::new(
            &[("mar", "a", Both), ("loja", "b", Both), ("azul", "c", Both)],
            &["LOJA MAR", "LOJA AZUL", "LOJA", "AZUL", "OUTRA"],
        )
    }

    // S-004/AC-8 and SP-010/TC-2
    #[test]
    fn s004_ac8_what_was_decided_before_and_what_matches_now_is_evaluated_again() {
        let memory = three_rules();
        let outcome = memory.change("rule 2", to_text("azul")).unwrap();
        // "LOJA" is let go and "AZUL" taken from the newer rule; "LOJA AZUL"
        // stays, and what the oldest decides is not matched any more.
        assert_eq!(outcome.changed_count, 2);
        assert_eq!(outcome.rule.decided_count, 2);
        assert_eq!(outcome.rule.category_name, "name of b");
        assert_eq!(outcome.held_back, []);
        let expected = [
            ("LOJA MAR", "a"),
            ("LOJA AZUL", "b"),
            ("LOJA", NONE),
            ("AZUL", "b"),
            ("OUTRA", NONE),
        ];
        for (description, category) in expected {
            assert_eq!(memory.category(description), category, "{description}");
        }
        assert_eq!(outcome.rule.rule.sequence, 2);
        assert_eq!(memory.rules.borrow()[1], outcome.rule.rule);
    }

    // S-004/AC-8
    #[test]
    fn s004_ac8_only_an_older_rule_holds_a_change_back() {
        let memory = three_rules();
        let outcome = memory.change("rule 2", to_text("mar")).unwrap();
        assert_eq!(outcome.rule.decided_count, 0);
        let held: Vec<_> = outcome.held_back.iter().map(|one| &one.rule_id).collect();
        assert_eq!(held, ["rule 1"]);
        assert_eq!(memory.category("LOJA AZUL"), "c", "of the newer rule now");
        let direction = RuleChange {
            direction: Some(In),
            ..RuleChange::default()
        };
        let outcome = memory.change("rule 1", direction).unwrap();
        assert_eq!((outcome.rule.decided_count, outcome.changed_count), (0, 1));
        assert_eq!(memory.category("LOJA MAR"), "b", "released by the older");
    }

    // SP-010/TC-6
    #[test]
    fn a_text_kept_by_an_earlier_version_is_checked_when_it_stays() {
        let memory = Memory::new(
            &[("a\u{200B}b", "a", Both), ("LO\u{200B}JA", "a", Both)],
            &[],
        );
        let to_b = || RuleChange {
            category_id: Some("b".into()),
            ..RuleChange::default()
        };
        let refused = Err(RuleRefused::TextInvalid(RuleTextInvalid::TooShort));
        assert_eq!(memory.change("rule 1", to_b()), refused);
        let outcome = memory.change("rule 2", to_b()).unwrap();
        assert_eq!(outcome.rule.rule.text, "LOJA");
    }

    #[test]
    fn a_change_that_is_refused_writes_nothing() {
        let memory = three_rules();
        let before = memory.rules.borrow().clone();
        let to_category = |id: &str| RuleChange {
            category_id: Some(id.into()),
            ..RuleChange::default()
        };
        for (rule, category, refused) in [
            ("rule 9", "a", RuleRefused::RuleUnknown),
            ("rule 2", "z", RuleRefused::CategoryUnknown),
            ("rule 2", NONE, RuleRefused::CategoryUncategorized),
        ] {
            let result = memory.change(rule, to_category(category));
            assert_eq!(result, Err(refused));
        }
        assert_eq!(*memory.rules.borrow(), before);
        assert_eq!(memory.delete("rule 9"), None);
    }

    // S-004/AC-9
    #[test]
    fn s004_ac9_what_a_deleted_rule_decided_goes_to_the_oldest_that_is_left() {
        let memory = three_rules();
        assert_eq!(memory.delete("rule 2"), Some(2));
        for (description, category) in [
            ("LOJA MAR", "a"),
            ("LOJA AZUL", "c"),
            ("LOJA", NONE),
            ("AZUL", "c"),
        ] {
            assert_eq!(memory.category(description), category, "{description}");
        }
        assert_eq!(memory.rules.borrow().len(), 2);
    }

    // SP-008, Behavior 5: a text that an earlier version kept matches nothing.
    #[test]
    fn a_rule_of_invisible_characters_leaves_nothing_behind() {
        for (text, left) in [("\u{3164}\u{3164}\u{3164}", None), ("loja", Some(1))] {
            let memory = Memory::new(&[(text, "a", Both)], &["LOJA"]);
            let by_hand = CategoryAssignment {
                transaction_id: "LOJA".into(),
                category_id: "a".into(),
                source: AssignmentSource::Manual,
            };
            memory.replace(&[by_hand]).unwrap();
            let delete = DeleteRule {
                categories: &memory,
                rules: &memory,
                transactions: &memory,
                assignments: &memory,
                current_owner: &memory,
            };
            let deletion = delete.run("rule 1").unwrap().unwrap();
            let told = deletion.left_by_hand.map(|left| left.transaction_count);
            assert_eq!(told, left, "{text:?}");
        }
    }

    // SP-010, Behavior 2
    #[test]
    fn sp010_a_change_is_previewed_at_the_age_of_the_rule() {
        let memory = three_rules();
        let held = |rule: &str, count| vec![(rule.to_string(), count)];
        // As the newest, the two others stand before it.
        let as_newest = vec![("rule 1".to_string(), 1), ("rule 2".to_string(), 2)];
        assert_eq!(memory.preview("loja", None), (0, as_newest));
        assert_eq!(
            memory.preview("loja", Some("rule 2")),
            (2, held("rule 1", 1))
        );
        assert_eq!(memory.preview("loja", Some("rule 1")), (3, vec![]));
        assert_eq!(memory.preview("azul", Some("rule 2")), (2, vec![]));
    }
}
