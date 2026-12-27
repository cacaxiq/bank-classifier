//! Categorization: categories, rules and the starting data they come from.

mod assignment;
mod category;
mod matching;
mod rule;
mod starting_data;
mod use_cases;

pub use assignment::{
    AssignCategories, AssignmentRepository, AssignmentSource, CategoryAssignment,
    TransactionLookup, TransactionText,
};
pub use category::{Category, CategoryKind, CategorySummary};
pub use matching::RuleMatcher;
pub use rule::{Rule, RuleDirection, RuleOrigin};
pub use starting_data::{
    StartingCategory, StartingData, StartingDataFlaw, StartingDataSource, StartingRule,
};
pub use use_cases::{
    CategoryRepository, ListCategories, LoadStartingData, LoadStartingDataError, RuleRepository,
};
