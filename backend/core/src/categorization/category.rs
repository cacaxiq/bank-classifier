use thiserror::Error;

use crate::shared::{clean_name, normalize, OwnerId};

/// Where a transaction is counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub owner: OwnerId,
    pub name: String,
    pub kind: CategoryKind,
    /// Only with kind `Spending`: bills, installments, loans.
    pub fixed_commitment: bool,
}

/// Decides how a category counts in the totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryKind {
    Income,
    Spending,
    InternalTransfer,
    Uncategorized,
}

impl CategoryKind {
    /// The uncategorized category is the only one the product needs to exist.
    pub fn is_system(self) -> bool {
        self == CategoryKind::Uncategorized
    }
}

/// The name of a category: 1 to 60 characters, all of them visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryName(String);

/// What a category can never have, whatever the others are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CategoryInvalid {
    #[error("a category name has 1 to {} characters", CategoryName::MAX_LENGTH)]
    Name,
    #[error("only a spending category is a fixed commitment")]
    FixedCommitment,
    /// Every owner has one already, and there is never another.
    #[error("no category becomes the uncategorized one")]
    Kind,
}

impl CategoryName {
    pub const MAX_LENGTH: usize = 60;

    pub fn new(text: &str) -> Result<Self, CategoryInvalid> {
        let text = clean_name(text);
        // Accents alone would leave nothing to compare the name by.
        if normalize(&text).is_empty() || text.chars().count() > Self::MAX_LENGTH {
            return Err(CategoryInvalid::Name);
        }
        Ok(CategoryName(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A category as the person asks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCategory {
    name: CategoryName,
    kind: CategoryKind,
    fixed_commitment: bool,
}

impl NewCategory {
    pub fn new(
        name: &str,
        kind: CategoryKind,
        fixed_commitment: bool,
    ) -> Result<Self, CategoryInvalid> {
        if kind.is_system() {
            return Err(CategoryInvalid::Kind);
        }
        if fixed_commitment && kind != CategoryKind::Spending {
            return Err(CategoryInvalid::FixedCommitment);
        }
        Ok(NewCategory {
            name: CategoryName::new(name)?,
            kind,
            fixed_commitment,
        })
    }

    pub(super) fn into_category(self, id: String, owner: OwnerId) -> Category {
        Category {
            id,
            owner,
            name: self.name.0,
            kind: self.kind,
            fixed_commitment: self.fixed_commitment,
        }
    }
}

/// What the person asks to change; what is absent stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CategoryChange {
    name: Option<CategoryName>,
    kind: Option<CategoryKind>,
    fixed_commitment: Option<bool>,
}

impl CategoryChange {
    pub fn new(
        name: Option<&str>,
        kind: Option<CategoryKind>,
        fixed_commitment: Option<bool>,
    ) -> Result<Self, CategoryInvalid> {
        if kind.is_some_and(CategoryKind::is_system) {
            return Err(CategoryInvalid::Kind);
        }
        let leaves_spending = kind.is_some_and(|kind| kind != CategoryKind::Spending);
        if fixed_commitment == Some(true) && leaves_spending {
            return Err(CategoryInvalid::FixedCommitment);
        }
        Ok(CategoryChange {
            name: name.map(CategoryName::new).transpose()?,
            kind,
            fixed_commitment,
        })
    }

    pub(super) fn has_kind(&self) -> bool {
        self.kind.is_some()
    }

    /// The category as it will be. Leaving `Spending` takes the mark away.
    pub(super) fn apply(
        self,
        current: CategorySummary,
        owner: OwnerId,
    ) -> Result<Category, CategoryInvalid> {
        let kind = self.kind.unwrap_or(current.kind);
        let can_be_fixed = kind == CategoryKind::Spending;
        if self.fixed_commitment == Some(true) && !can_be_fixed {
            return Err(CategoryInvalid::FixedCommitment);
        }
        Ok(Category {
            id: current.id,
            owner,
            name: self.name.map_or(current.name, |name| name.0),
            kind,
            fixed_commitment: can_be_fixed
                && self.fixed_commitment.unwrap_or(current.fixed_commitment),
        })
    }
}

/// A category as it is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySummary {
    pub id: String,
    pub name: String,
    pub kind: CategoryKind,
    pub fixed_commitment: bool,
    pub transaction_count: u32,
    pub rule_count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use CategoryKind::{Income, InternalTransfer, Spending};

    // S-004/AC-2
    #[test]
    fn a_name_has_1_to_60_visible_characters() {
        let name = CategoryName::new("  Ginásio\u{200B}  e\tDESPORTO ").unwrap();
        assert_eq!(name.as_str(), "Ginásio e DESPORTO");
        // Characters, not bytes, and counted after the cleaning.
        assert!(CategoryName::new(&"ã\u{200B}".repeat(60)).is_ok());
        for text in ["", "  ", "\u{301}", "\u{200B}", &"a".repeat(61)] {
            assert_eq!(CategoryName::new(text), Err(CategoryInvalid::Name));
        }
    }

    // S-004/AC-4
    #[test]
    fn only_a_spending_category_is_asked_to_be_a_fixed_commitment() {
        let refused = CategoryInvalid::FixedCommitment;
        assert!(NewCategory::new("A", Spending, true).is_ok());
        assert!(CategoryChange::new(None, Some(Spending), Some(true)).is_ok());
        for kind in [Income, InternalTransfer] {
            assert!(NewCategory::new("A", kind, false).is_ok());
            assert_eq!(NewCategory::new("A", kind, true), Err(refused));
            assert!(CategoryChange::new(None, Some(kind), Some(false)).is_ok());
            let change = CategoryChange::new(None, Some(kind), Some(true));
            assert_eq!(change, Err(refused));
        }
    }

    // S-004/AC-6
    #[test]
    fn no_category_becomes_the_uncategorized_one() {
        let kind = CategoryKind::Uncategorized;
        let refused = CategoryInvalid::Kind;
        assert_eq!(NewCategory::new("A", kind, false), Err(refused));
        assert_eq!(CategoryChange::new(None, Some(kind), None), Err(refused));
    }

    // S-004/AC-4 and AC-11
    #[test]
    fn the_mark_goes_when_the_category_leaves_spending_and_only_then() {
        let refused = Err(CategoryInvalid::FixedCommitment);
        for (was, asked_kind, asked_mark, expected) in [
            ((Spending, true), None, None, Ok((Spending, true))),
            ((Spending, true), Some(Spending), None, Ok((Spending, true))),
            ((Spending, true), Some(Income), None, Ok((Income, false))),
            (
                (Spending, true),
                Some(InternalTransfer),
                Some(false),
                Ok((InternalTransfer, false)),
            ),
            ((Spending, true), None, Some(false), Ok((Spending, false))),
            ((Spending, false), None, Some(true), Ok((Spending, true))),
            ((Income, false), Some(Spending), None, Ok((Spending, false))),
            (
                (Income, false),
                Some(Spending),
                Some(true),
                Ok((Spending, true)),
            ),
            ((Income, false), None, Some(false), Ok((Income, false))),
            ((Income, false), None, Some(true), refused),
            ((InternalTransfer, false), None, Some(true), refused),
            (
                (CategoryKind::Uncategorized, false),
                None,
                Some(true),
                refused,
            ),
        ] {
            let current = CategorySummary {
                id: "id".into(),
                name: "Nome".into(),
                kind: was.0,
                fixed_commitment: was.1,
                transaction_count: 3,
                rule_count: 1,
            };
            let change = CategoryChange::new(None, asked_kind, asked_mark).unwrap();
            let after = change.apply(current, OwnerId::new("owner"));
            let told = after.map(|after| {
                assert_eq!((after.id.as_str(), after.name.as_str()), ("id", "Nome"));
                (after.kind, after.fixed_commitment)
            });
            assert_eq!(told, expected, "{was:?} {asked_kind:?} {asked_mark:?}");
        }
    }
}
