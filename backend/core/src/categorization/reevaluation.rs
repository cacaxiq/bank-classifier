//! What a rule does to the transactions it matches: the re-evaluation policy
//! (architecture 1.3) and the breakdown the person is told.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use super::assignment::{AssignedTransaction, AssignmentSource, CategoryAssignment};
use super::matching::RuleMatcher;
use super::rule::Rule;
use crate::shared::normalize;

/// The transactions a rule matches, told apart by who decides them.
#[derive(Debug, PartialEq, Eq)]
pub struct Breakdown<'a> {
    /// Those that no older rule matches.
    pub applies_count: u32,
    /// Each older rule that decides some of them, the oldest first.
    pub held_back: Vec<(&'a Rule, u32)>,
    /// Some of the different descriptions counted in `applies_count`.
    pub examples: Vec<Example>,
}

/// A description, and how many of the transactions have exactly it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub description: String,
    pub count: u32,
}

impl Example {
    /// How many are told at most.
    pub const MAX: usize = 5;

    /// The most numerous first, then in alphabetical order.
    fn of(descriptions: HashMap<&str, u32>) -> Vec<Self> {
        let mut all: Vec<_> = descriptions.into_iter().collect();
        all.sort_by_cached_key(|(description, count)| {
            (Reverse(*count), normalize(description), *description)
        });
        all.truncate(Self::MAX);
        let example = |(description, count): (&str, u32)| Example {
            description: description.to_string(),
            count,
        };
        all.into_iter().map(example).collect()
    }
}

impl<'a> Breakdown<'a> {
    /// `matched` are the transactions the rule matches, `older` the rules
    /// older than it. What was set by hand is not counted.
    pub fn of(
        matched: &[AssignedTransaction],
        older: &'a RuleMatcher,
        uncategorized: &str,
    ) -> Self {
        let mut applies_count = 0;
        let mut held_back = BTreeMap::new();
        let mut descriptions = HashMap::new();
        for transaction in open_to_rules(matched, uncategorized) {
            let text = &transaction.text;
            match older.deciding(&text.normalized_description, text.direction) {
                Some(rule) => held_back.entry(rule.sequence).or_insert((rule, 0)).1 += 1,
                None => {
                    applies_count += 1;
                    *descriptions.entry(text.description.as_str()).or_insert(0) += 1;
                }
            }
        }
        Breakdown {
            applies_count,
            held_back: held_back.into_values().collect(),
            examples: Example::of(descriptions),
        }
    }

    pub fn match_count(&self) -> u32 {
        let held_back: u32 = self.held_back.iter().map(|(_, count)| count).sum();
        self.applies_count + held_back
    }
}

/// What has to be written after the rules changed.
#[derive(Debug, PartialEq, Eq)]
pub struct Reevaluation {
    /// Only those that are not as they were.
    pub assignments: Vec<CategoryAssignment>,
    /// How many of them are of another category than before.
    pub changed_count: u32,
}

impl Reevaluation {
    /// Evaluates the transactions again against all current rules: the oldest
    /// that matches decides. What was set by hand is never touched.
    pub fn of(
        transactions: &[AssignedTransaction],
        rules: &RuleMatcher,
        uncategorized: &str,
    ) -> Self {
        let mut changed_count = 0;
        let mut assignments = Vec::new();
        for transaction in open_to_rules(transactions, uncategorized) {
            let assignment = rules.assign(&transaction.text, uncategorized);
            if assignment.category_id != transaction.category_id {
                changed_count += 1;
            } else if assignment.source == transaction.source {
                continue;
            }
            assignments.push(assignment);
        }
        Reevaluation {
            assignments,
            changed_count,
        }
    }
}

/// What was set by hand is protected, but only together with a category: an
/// earlier version also kept "no category" as set by hand (ADR 0017).
fn open_to_rules<'a>(
    transactions: &'a [AssignedTransaction],
    uncategorized: &'a str,
) -> impl Iterator<Item = &'a AssignedTransaction> {
    transactions.iter().filter(move |transaction| {
        transaction.source != AssignmentSource::Manual || transaction.category_id == uncategorized
    })
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::super::assignment::TransactionText;
    use super::super::rule::{RuleDirection, RuleOrigin};
    use super::*;
    use crate::shared::{Direction, OwnerId};

    const NONE: &str = "uncategorized";

    /// The category of a rule is "category of" its text.
    fn rule(sequence: u32, text: &str) -> Rule {
        Rule {
            id: format!("rule {sequence}"),
            owner: OwnerId::new("owner"),
            text: text.into(),
            direction: RuleDirection::Both,
            category_id: format!("category of {text}"),
            origin: RuleOrigin::Own,
            sequence,
            created_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    fn by_rule(sequence: u32) -> AssignmentSource {
        AssignmentSource::Rule {
            rule_id: format!("rule {sequence}"),
        }
    }

    fn transaction(
        description: &str,
        category_id: &str,
        source: AssignmentSource,
    ) -> AssignedTransaction {
        AssignedTransaction {
            text: TransactionText {
                transaction_id: format!("id of {description}"),
                description: description.into(),
                normalized_description: normalize(description),
                direction: Direction::Out,
            },
            category_id: category_id.into(),
            source,
        }
    }

    /// The category given to each transaction written, and the count.
    fn reevaluated(rules: Vec<Rule>, before: &[AssignedTransaction]) -> (Vec<String>, u32) {
        let after = Reevaluation::of(before, &RuleMatcher::new(rules), NONE);
        let categories = after.assignments.into_iter().map(|one| one.category_id);
        (categories.collect(), after.changed_count)
    }

    #[test]
    fn what_was_set_by_hand_is_never_touched_or_counted() {
        let by_hand = [transaction("LOJA", "chosen", AssignmentSource::Manual)];
        assert_eq!(reevaluated(vec![rule(1, "loja")], &by_hand), (vec![], 0));
        for older in [vec![], vec![rule(1, "loja")]] {
            let older = RuleMatcher::new(older);
            assert_eq!(Breakdown::of(&by_hand, &older, NONE).match_count(), 0);
        }
    }

    // S-003/AC-12
    #[test]
    fn what_an_earlier_version_left_by_hand_without_a_category_is_open() {
        let left = [transaction("LOJA", NONE, AssignmentSource::Manual)];
        let expected = (vec!["category of loja".to_string()], 1);
        assert_eq!(reevaluated(vec![rule(1, "loja")], &left), expected);
        let nothing_older = RuleMatcher::new(vec![]);
        assert_eq!(Breakdown::of(&left, &nothing_older, NONE).applies_count, 1);
        // Without a rule for it, it stays as it is for the person.
        assert_eq!(reevaluated(vec![], &left), (vec![NONE.to_string()], 0));
    }

    // S-003/AC-7
    #[test]
    fn the_older_rule_keeps_its_transactions_in_both_orders_of_creation() {
        for [older, newer] in [["loja", "loja grande"], ["loja grande", "loja"]] {
            let category = format!("category of {older}");
            let undecided = transaction("LOJA GRANDE", NONE, AssignmentSource::Default);
            let rules = || vec![rule(2, newer), rule(1, older)];
            let expected = (vec![category.clone()], 1);
            assert_eq!(reevaluated(rules(), &[undecided]), expected);
            let decided = transaction("LOJA GRANDE", &category, by_rule(1));
            assert_eq!(reevaluated(rules(), &[decided]), (vec![], 0));
        }
    }

    #[test]
    fn only_a_transaction_of_another_category_counts_as_changed() {
        let category = "category of loja";
        // Moved there when another category was deleted: the rule decides it
        // from now on, and it stays where it is.
        let moved = transaction("LOJA", category, AssignmentSource::Default);
        let expected = (vec![category.to_string()], 0);
        assert_eq!(reevaluated(vec![rule(1, "loja")], &[moved]), expected);
        // A rule that decided and is no longer there.
        let orphan = transaction("LOJA", category, by_rule(7));
        assert_eq!(reevaluated(vec![], &[orphan]), (vec![NONE.into()], 1));
    }

    #[test]
    fn the_breakdown_groups_by_the_oldest_rule_that_matches() {
        let matched = [
            "LOJA AZUL MAR",
            "LOJA AZUL",
            "LOJA MAR",
            "LOJA MAR 2",
            "LOJA",
        ]
        .map(|text| transaction(text, NONE, AssignmentSource::Default));
        let older = RuleMatcher::new(vec![rule(5, "azul"), rule(3, "mar"), rule(4, "outra")]);
        let breakdown = Breakdown::of(&matched, &older, NONE);
        let held_back: Vec<_> = breakdown
            .held_back
            .iter()
            .map(|(rule, count)| (rule.sequence, *count))
            .collect();
        assert_eq!(held_back, [(3, 3), (5, 1)]);
        assert_eq!(breakdown.applies_count, 1);
        assert_eq!(breakdown.match_count(), 5);
        let example = |description: &str, count| Example {
            description: description.into(),
            count,
        };
        assert_eq!(breakdown.examples, [example("LOJA", 1)]);
    }

    #[test]
    fn the_examples_are_the_most_numerous_and_then_alphabetical() {
        let matched = [
            "Zebra", "Zebra", "Zebra", "Água", "Bola", "Bola", "ave", "Dado", "Casa", "água",
        ]
        .map(|text| transaction(text, NONE, AssignmentSource::Default));
        let nothing_older = RuleMatcher::new(vec![]);
        let breakdown = Breakdown::of(&matched, &nothing_older, NONE);
        let examples: Vec<_> = breakdown
            .examples
            .iter()
            .map(|example| (example.description.as_str(), example.count))
            .collect();
        let expected = [
            ("Zebra", 3),
            ("Bola", 2),
            ("Água", 1),
            ("água", 1),
            ("ave", 1),
        ];
        assert_eq!(examples, expected);
        assert_eq!(breakdown.applies_count, 10, "of all, not of the examples");
    }
}
