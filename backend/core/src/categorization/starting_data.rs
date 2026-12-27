use std::collections::HashSet;

use thiserror::Error;

use super::category::CategoryKind;
use super::rule::{Rule, RuleDirection};
use crate::shared::normalize;

/// The categories and rules delivered with the product. Data, not code. The
/// order of the rules is part of the data: it becomes their age.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingData {
    pub categories: Vec<StartingCategory>,
    pub rules: Vec<StartingRule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingCategory {
    /// How the rules of the same file name the category.
    pub key: String,
    pub name: String,
    pub kind: CategoryKind,
    pub fixed_commitment: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingRule {
    pub text: String,
    pub direction: RuleDirection,
    pub category_key: String,
}

/// Where the starting data is read from.
pub trait StartingDataSource {
    fn read(&self) -> Result<StartingData, StartingDataFlaw>;
}

/// What is wrong with a starting data file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StartingDataFlaw {
    #[error("the file is not in the format of the starting data")]
    Unreadable,
    #[error("the category key \"{0}\" is there twice")]
    KeyRepeated(String),
    #[error("the category name \"{0}\" is empty or there twice")]
    NameNotUnique(String),
    #[error("the category \"{0}\" has a fixed commitment and is not spending")]
    FixedCommitmentNotSpending(String),
    #[error("there must be exactly one uncategorized category")]
    NotOneUncategorized,
    #[error("the rule \"{text}\" names the unknown category \"{category_key}\"")]
    CategoryUnknown { text: String, category_key: String },
    #[error("the rule \"{0}\" is too short")]
    TextTooShort(String),
    #[error("the rule \"{later}\" can never apply: it contains the earlier rule \"{earlier}\"")]
    NeverApplies { later: String, earlier: String },
}

impl StartingData {
    /// Finds the first flaw. Data that passes can be loaded.
    pub fn check(&self) -> Result<(), StartingDataFlaw> {
        self.check_categories()?;
        self.check_rules()
    }

    fn check_categories(&self) -> Result<(), StartingDataFlaw> {
        let mut keys = HashSet::new();
        let mut names = HashSet::new();
        for category in &self.categories {
            if !keys.insert(category.key.as_str()) {
                return Err(StartingDataFlaw::KeyRepeated(category.key.clone()));
            }
            let name = normalize(&category.name);
            if name.is_empty() || !names.insert(name) {
                return Err(StartingDataFlaw::NameNotUnique(category.name.clone()));
            }
            if category.fixed_commitment && category.kind != CategoryKind::Spending {
                return Err(StartingDataFlaw::FixedCommitmentNotSpending(
                    category.name.clone(),
                ));
            }
        }
        let uncategorized = self
            .categories
            .iter()
            .filter(|category| category.kind == CategoryKind::Uncategorized);
        if uncategorized.count() != 1 {
            return Err(StartingDataFlaw::NotOneUncategorized);
        }
        Ok(())
    }

    fn check_rules(&self) -> Result<(), StartingDataFlaw> {
        let keys: HashSet<_> = self
            .categories
            .iter()
            .map(|category| category.key.as_str())
            .collect();
        let mut earlier: Vec<(String, &StartingRule)> = Vec::new();
        for rule in &self.rules {
            let text = normalize(&rule.text);
            if text.chars().count() < Rule::MIN_TEXT_LENGTH {
                return Err(StartingDataFlaw::TextTooShort(rule.text.clone()));
            }
            if !keys.contains(rule.category_key.as_str()) {
                return Err(StartingDataFlaw::CategoryUnknown {
                    text: rule.text.clone(),
                    category_key: rule.category_key.clone(),
                });
            }
            // The oldest rule wins, so an earlier rule contained in this one
            // decides everything this one could match.
            let hiding = earlier.iter().find(|(earlier_text, earlier_rule)| {
                text.contains(earlier_text.as_str())
                    && earlier_rule.direction.covers(rule.direction)
            });
            if let Some((_, hiding)) = hiding {
                return Err(StartingDataFlaw::NeverApplies {
                    later: rule.text.clone(),
                    earlier: hiding.text.clone(),
                });
            }
            earlier.push((text, rule));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn category(key: &str, kind: CategoryKind) -> StartingCategory {
        StartingCategory {
            key: key.to_string(),
            name: format!("Name of {key}"),
            kind,
            fixed_commitment: false,
        }
    }

    fn with_rules(rules: &[(&str, RuleDirection)]) -> StartingData {
        StartingData {
            categories: vec![
                category("shops", CategoryKind::Spending),
                category("none", CategoryKind::Uncategorized),
            ],
            rules: rules
                .iter()
                .map(|(text, direction)| StartingRule {
                    text: text.to_string(),
                    direction: *direction,
                    category_key: "shops".to_string(),
                })
                .collect(),
        }
    }

    // SP-002/TC-6
    #[test]
    fn sp002_tc6_a_general_rule_before_a_specific_one_is_refused_naming_both() {
        use RuleDirection::{Both, In, Out};
        for (earlier, later) in [(Both, Both), (Both, In), (Out, Out)] {
            let data = with_rules(&[("Contínente", earlier), ("CONTINENTE  Combustível", later)]);
            let flaw = data.check().unwrap_err();
            assert_eq!(
                flaw,
                StartingDataFlaw::NeverApplies {
                    later: "CONTINENTE  Combustível".to_string(),
                    earlier: "Contínente".to_string(),
                }
            );
            let message = flaw.to_string();
            assert!(message.contains("Contínente") && message.contains("Combustível"));
        }
    }

    // SP-002/TC-6
    #[test]
    fn sp002_tc6_a_rule_that_can_still_apply_is_accepted() {
        use RuleDirection::{Both, In, Out};
        for rules in [
            &[("CONTINENTE COMBUSTIVEL", Both), ("CONTINENTE", Both)],
            &[("JUROS", Out), ("JUROS", In)],
            &[("JUROS", Out), ("JUROS CREDITO", Both)],
        ] {
            assert_eq!(with_rules(rules).check(), Ok(()), "{rules:?}");
        }
    }

    #[test]
    fn a_rule_needs_three_characters_and_a_known_category() {
        let short = with_rules(&[(" é  a", RuleDirection::Both)]);
        assert_eq!(
            short.check(),
            Ok(()),
            "three characters, one of them a space"
        );
        let short = with_rules(&[(" éa ", RuleDirection::Both)]);
        assert_eq!(
            short.check(),
            Err(StartingDataFlaw::TextTooShort(" éa ".to_string()))
        );
        let mut unknown = with_rules(&[("LOJA", RuleDirection::Both)]);
        unknown.rules[0].category_key = "missing".to_string();
        assert_eq!(
            unknown.check(),
            Err(StartingDataFlaw::CategoryUnknown {
                text: "LOJA".to_string(),
                category_key: "missing".to_string(),
            })
        );
    }

    #[test]
    fn categories_have_unique_keys_and_names_and_one_is_uncategorized() {
        let flaw_after = |change: fn(&mut Vec<StartingCategory>)| {
            let mut data = with_rules(&[]);
            change(&mut data.categories);
            data.check().unwrap_err()
        };
        assert_eq!(
            flaw_after(|all| all.push(category("shops", CategoryKind::Income))),
            StartingDataFlaw::KeyRepeated("shops".to_string())
        );
        assert_eq!(
            flaw_after(|all| all[1].name = "NAME of  shops".to_string()),
            StartingDataFlaw::NameNotUnique("NAME of  shops".to_string())
        );
        assert_eq!(
            flaw_after(|all| all[1].name = " ".to_string()),
            StartingDataFlaw::NameNotUnique(" ".to_string())
        );
        assert_eq!(
            flaw_after(|all| all[1].fixed_commitment = true),
            StartingDataFlaw::FixedCommitmentNotSpending("Name of none".to_string())
        );
        assert_eq!(
            flaw_after(|all| all.truncate(1)),
            StartingDataFlaw::NotOneUncategorized
        );
        assert_eq!(
            flaw_after(|all| all.push(category("more", CategoryKind::Uncategorized))),
            StartingDataFlaw::NotOneUncategorized
        );
    }
}
