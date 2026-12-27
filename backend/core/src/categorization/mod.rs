//! Categorization: categories, rules and the starting data they come from.

mod assignment;
mod card_payments;
mod category;
mod change;
mod correction;
mod manage;
mod matching;
mod purge;
mod reevaluation;
mod rule;
mod rule_text;
mod starting_data;
mod use_cases;

pub use assignment::{
    AssignCategories, AssignedTransaction, AssignmentRepository, AssignmentSource,
    CategoryAssignment, KeptSources, TransactionLookup, TransactionText,
};
pub use card_payments::{CardPaymentCategories, FindCardPaymentCategories};
pub use category::{
    Category, CategoryChange, CategoryInvalid, CategoryKind, CategoryName, CategorySummary,
    NewCategory,
};
pub use change::{ChangeRule, DeleteRule, RuleChange, RuleDeletion};
pub use correction::{
    CorrectCategory, CorrectCategoryError, CreateRule, HeldBack, NewRule, PreviewRule, RuleOutcome,
    RulePreview, RuleProposal, RuleRefused,
};
pub use manage::{
    CategoryDeletion, CategoryRefused, ChangeCategory, CreateCategory, DeleteCategory,
    RulesOfDeleted,
};
pub use matching::RuleMatcher;
pub use purge::{CategorizationPurge, StartAgain};
pub use reevaluation::{Example, LeftByHand};
pub use rule::{Rule, RuleDirection, RuleOrigin, RulePage, RuleSummary};
pub use rule_text::{rule_text_of, RuleText, RuleTextInvalid};
pub use starting_data::{
    StartingCategory, StartingData, StartingDataFlaw, StartingDataSource, StartingRule,
};
pub use use_cases::{
    CategoryRepository, ListCategories, ListRules, LoadStartingData, LoadStartingDataError,
    RuleRepository,
};
