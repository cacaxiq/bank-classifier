//! Which rule decides the category of a transaction (ADR 0011).

use super::assignment::{AssignmentSource, CategoryAssignment, TransactionText};
use super::rule::{Rule, RuleDirection};
use crate::shared::{normalize, Direction};

impl RuleDirection {
    pub fn fits(self, direction: Direction) -> bool {
        match self {
            RuleDirection::Both => true,
            RuleDirection::In => direction == Direction::In,
            RuleDirection::Out => direction == Direction::Out,
        }
    }
}

/// The rules of one owner, ready to look at many transactions.
pub struct RuleMatcher {
    /// The oldest first, each with its normalized text.
    rules: Vec<(String, Rule)>,
}

impl RuleMatcher {
    /// The order in which the rules are given does not matter.
    pub fn new(rules: Vec<Rule>) -> Self {
        let mut rules: Vec<_> = rules
            .into_iter()
            .map(|rule| (normalize(&rule.text), rule))
            // An earlier version could keep a text of invisible characters
            // only; without them it would be in every description.
            .filter(|(text, _)| !text.is_empty())
            .collect();
        rules.sort_by_key(|(_, rule)| rule.sequence);
        RuleMatcher { rules }
    }

    /// Of the rules whose text is in the description and whose direction fits,
    /// the oldest — whatever the length of the texts.
    pub fn deciding(&self, normalized_description: &str, direction: Direction) -> Option<&Rule> {
        self.rules
            .iter()
            .find(|(text, rule)| {
                rule.direction.fits(direction) && normalized_description.contains(text)
            })
            .map(|(_, rule)| rule)
    }

    /// What the rules give a transaction: the category of the one that decides
    /// or, without one, the uncategorized category.
    pub fn assign(&self, transaction: &TransactionText, uncategorized: &str) -> CategoryAssignment {
        let deciding = self.deciding(&transaction.normalized_description, transaction.direction);
        let (category_id, source) = match deciding {
            Some(rule) => (
                rule.category_id.clone(),
                AssignmentSource::Rule {
                    rule_id: rule.id.clone(),
                },
            ),
            None => (uncategorized.to_string(), AssignmentSource::Default),
        };
        CategoryAssignment {
            transaction_id: transaction.transaction_id.clone(),
            category_id,
            source,
        }
    }
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::super::rule::RuleOrigin;
    use super::*;
    use crate::shared::OwnerId;

    fn rule(sequence: u32, text: &str, direction: RuleDirection) -> Rule {
        Rule {
            id: format!("rule {sequence}"),
            owner: OwnerId::new("owner"),
            text: text.into(),
            direction,
            category_id: "category".into(),
            origin: RuleOrigin::Own,
            sequence,
            // The newest instant for the oldest rule: it takes no part.
            created_at: OffsetDateTime::from_unix_timestamp(1_000 - i64::from(sequence)).unwrap(),
        }
    }

    /// The sequence of the rule that decides.
    fn deciding(rules: &[Rule], description: &str, direction: Direction) -> Option<u32> {
        RuleMatcher::new(rules.to_vec())
            .deciding(&normalize(description), direction)
            .map(|rule| rule.sequence)
    }

    #[test]
    fn a_text_is_found_anywhere_ignoring_case_and_accents() {
        let rules = [rule(1, "Farmácia  São", RuleDirection::Both)];
        for description in [
            "FARMACIA SAO JOAO",
            "COMPRA 0000 farmácia são joão",
            "COMPRA FARMÁCIA SÃO",
        ] {
            assert_eq!(deciding(&rules, description, Direction::Out), Some(1));
        }
        for description in ["FARMACIA", "FARMACIASAO", "SAO FARMACIA", ""] {
            assert_eq!(deciding(&rules, description, Direction::Out), None);
        }
    }

    #[test]
    fn the_direction_of_the_rule_must_fit() {
        for (direction, on_in, on_out) in [
            (RuleDirection::Both, true, true),
            (RuleDirection::In, true, false),
            (RuleDirection::Out, false, true),
        ] {
            let rules = [rule(1, "juros", direction)];
            assert_eq!(deciding(&rules, "JUROS", Direction::In).is_some(), on_in);
            assert_eq!(deciding(&rules, "JUROS", Direction::Out).is_some(), on_out);
        }
        // An older rule for the other direction does not stand in the way.
        let rules = [
            rule(1, "juros", RuleDirection::Out),
            rule(2, "juros", RuleDirection::In),
        ];
        assert_eq!(deciding(&rules, "JUROS", Direction::In), Some(2));
    }

    #[test]
    fn the_oldest_wins_whatever_the_lengths_and_the_order_given() {
        for texts in [["loja", "loja inventada"], ["loja inventada", "loja"]] {
            let older = rule(3, texts[0], RuleDirection::Both);
            let newer = rule(7, texts[1], RuleDirection::Both);
            for rules in [[older.clone(), newer.clone()], [newer, older]] {
                let decided = deciding(&rules, "COMPRA LOJA INVENTADA", Direction::Out);
                assert_eq!(decided, Some(3));
            }
        }
    }

    // SP-010/TC-6
    #[test]
    fn invisible_characters_take_no_part_and_alone_match_nothing() {
        let rules = [
            rule(1, "\u{3164}\u{3164}\u{3164}", RuleDirection::Both),
            rule(2, "LO\u{200B}JA", RuleDirection::Both),
        ];
        for description in ["LOJA", "L\u{2060}OJA"] {
            assert_eq!(deciding(&rules, description, Direction::Out), Some(2));
        }
        assert_eq!(deciding(&rules, "OUTRA", Direction::Out), None);
    }

    #[test]
    fn without_a_match_no_rule_decides() {
        assert_eq!(deciding(&[], "LOJA", Direction::Out), None);
        let rules = [rule(1, "outra", RuleDirection::Both)];
        assert_eq!(deciding(&rules, "LOJA", Direction::Out), None);
    }
}
