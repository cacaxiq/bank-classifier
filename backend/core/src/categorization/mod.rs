//! Categorization: categories, rules and the starting data they come from.

mod category;
mod rule;
mod starting_data;
mod use_cases;

pub use category::{Category, CategoryKind, CategorySummary};
pub use rule::{Rule, RuleDirection, RuleOrigin};
pub use starting_data::{
    StartingCategory, StartingData, StartingDataFlaw, StartingDataSource, StartingRule,
};
pub use use_cases::{
    CategoryRepository, ListCategories, LoadStartingData, LoadStartingDataError, RuleRepository,
};
