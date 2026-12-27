use thiserror::Error;
use time::{Date, OffsetDateTime};

use crate::shared::{clean_name, normalize, OwnerId};

/// A bank account the person keeps in the product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub owner: OwnerId,
    pub name: AccountName,
    pub account_type: AccountType,
    pub created_at: OffsetDateTime,
}

/// Set when the account is created; it does not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountType {
    Checking,
    CreditCard,
}

/// The name of an account: 1 to 80 characters, all of them visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountName {
    text: String,
    normalized: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("an account name has 1 to {} characters", AccountName::MAX_LENGTH)]
pub struct AccountNameInvalid;

impl AccountName {
    pub const MAX_LENGTH: usize = 80;

    pub fn new(text: &str) -> Result<Self, AccountNameInvalid> {
        let text = clean_name(text);
        let normalized = normalize(&text);
        // Accents alone would leave nothing to compare the name by.
        if normalized.is_empty() || text.chars().count() > Self::MAX_LENGTH {
            return Err(AccountNameInvalid);
        }
        Ok(AccountName { text, normalized })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The form that is unique for the owner.
    pub fn normalized(&self) -> &str {
        &self.normalized
    }
}

/// An account as it is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSummary {
    pub id: String,
    pub name: String,
    pub account_type: AccountType,
    pub has_mapping: bool,
    pub transaction_count: u32,
    /// Of the first and of the last movement; nothing without movements.
    pub movement_dates: Option<(Date, Date)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed_and_compared_normalized() {
        let name = AccountName::new("  Conta à ordem CGD ").unwrap();
        assert_eq!(name.as_str(), "Conta à ordem CGD");
        assert_eq!(name.normalized(), "conta a ordem cgd");
    }

    #[test]
    fn a_name_has_1_to_80_characters() {
        // Characters, not bytes.
        assert!(AccountName::new(&"ã".repeat(80)).is_ok());
        assert!(AccountName::new(&format!(" {} ", "a".repeat(80))).is_ok());
        // Counted after the cleaning.
        assert!(AccountName::new(&"a\u{200B}".repeat(80)).is_ok());
        let too_long = "a".repeat(81);
        for text in ["", "   ", "\u{301}", "\u{200B}", &too_long] {
            assert_eq!(AccountName::new(text), Err(AccountNameInvalid), "{text:?}");
        }
    }
}
