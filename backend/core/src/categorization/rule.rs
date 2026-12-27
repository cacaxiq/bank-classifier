use time::OffsetDateTime;

use crate::shared::{Direction, OwnerId};

/// "The description contains this text", for a direction, gives a category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub owner: OwnerId,
    pub text: String,
    pub direction: RuleDirection,
    pub category_id: String,
    pub origin: RuleOrigin,
    /// The age of the rule: the lowest is the oldest, and the oldest rule that
    /// matches a transaction wins (ADR 0011).
    pub sequence: u32,
    pub created_at: OffsetDateTime,
}

impl Rule {
    /// Of the normalized text, in characters.
    pub const MIN_TEXT_LENGTH: usize = 3;
    /// Of the text and of the normalized text, in characters.
    pub const MAX_TEXT_LENGTH: usize = 100;
}

/// A rule as it is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSummary {
    pub rule: Rule,
    pub category_name: String,
    /// The transactions whose category comes from the rule.
    pub decided_count: u32,
}

pub struct RulePage {
    pub items: Vec<RuleSummary>,
    /// Of all the rules that match, not of the page.
    pub total_count: u32,
}

/// The movements a rule looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleDirection {
    In,
    Out,
    Both,
}

impl RuleDirection {
    /// Whether every movement `other` looks at is also looked at by `self`.
    pub fn covers(self, other: RuleDirection) -> bool {
        self == RuleDirection::Both || self == other
    }
}

impl From<Direction> for RuleDirection {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::In => RuleDirection::In,
            Direction::Out => RuleDirection::Out,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleOrigin {
    /// Delivered with the product.
    Starting,
    /// Made by the person.
    Own,
}
