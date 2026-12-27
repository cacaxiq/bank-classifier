//! Categorization: categories, rules and the starting data they come from.

mod assignment;
mod card_payments;
mod category;
mod change;
mod correction;
mod matching;
mod reevaluation;
mod rule;
mod rule_text;
mod starting_data;
mod use_cases;

pub use assignment::{
    AssignCategories, AssignedTransaction, AssignmentRepository, AssignmentSource,
    CategoryAssignment, TransactionLookup, TransactionText,
};
pub use card_payments::{CardPaymentCategories, FindCardPaymentCategories};
pub use category::{Category, CategoryKind, CategorySummary};
pub use change::{ChangeRule, DeleteRule, RuleChange};
pub use correction::{
    CorrectCategory, CorrectCategoryError, CreateRule, HeldBack, NewRule, PreviewRule, RuleOutcome,
    RulePreview, RuleProposal, RuleRefused,
};
pub use matching::RuleMatcher;
pub use reevaluation::Example;
pub use rule::{Rule, RuleDirection, RuleOrigin, RulePage, RuleSummary};
pub use rule_text::{rule_text_of, RuleText, RuleTextInvalid};
pub use starting_data::{
    StartingCategory, StartingData, StartingDataFlaw, StartingDataSource, StartingRule,
};
pub use use_cases::{
    CategoryRepository, ListCategories, ListRules, LoadStartingData, LoadStartingDataError,
    RuleRepository,
};
