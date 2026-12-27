//! `/categories`: where transactions are counted.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use bank_classifier_core::categorization::{self, ListCategories};
use serde::Serialize;

use crate::platform::application::Application;
use crate::platform::http::ApiError;

pub fn routes() -> Router<Application> {
    Router::new().route("/api/categories", get(list_categories))
}

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum CategoryKind {
    Income,
    Spending,
    InternalTransfer,
    Uncategorized,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Category {
    id: String,
    name: String,
    kind: CategoryKind,
    /// Only with kind `spending`: bills, installments, loans.
    fixed_commitment: bool,
    /// The uncategorized category: it can be renamed, never deleted.
    is_system: bool,
    transaction_count: u32,
    rule_count: u32,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/categories",
    operation_id = "listCategories",
    tag = "categorization",
    summary = "The person's categories, by name",
    responses(
        (status = 200, description = "The categories", body = Vec<Category>),
        (status = 401, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_categories(
    State(application): State<Application>,
) -> Result<Json<Vec<Category>>, ApiError> {
    let categories = application
        .run(|application, unit| {
            ListCategories {
                categories: unit,
                current_owner: &application.current_owner,
            }
            .run()
        })
        .await?;
    Ok(Json(categories.into_iter().map(Category::from).collect()))
}

impl From<categorization::CategoryKind> for CategoryKind {
    fn from(kind: categorization::CategoryKind) -> Self {
        match kind {
            categorization::CategoryKind::Income => CategoryKind::Income,
            categorization::CategoryKind::Spending => CategoryKind::Spending,
            categorization::CategoryKind::InternalTransfer => CategoryKind::InternalTransfer,
            categorization::CategoryKind::Uncategorized => CategoryKind::Uncategorized,
        }
    }
}

impl From<categorization::CategorySummary> for Category {
    fn from(category: categorization::CategorySummary) -> Self {
        Category {
            id: category.id,
            name: category.name,
            kind: category.kind.into(),
            fixed_commitment: category.fixed_commitment,
            is_system: category.kind.is_system(),
            transaction_count: category.transaction_count,
            rule_count: category.rule_count,
        }
    }
}
