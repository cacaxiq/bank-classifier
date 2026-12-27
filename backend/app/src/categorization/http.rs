//! `/categories`: where transactions are counted.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use bank_classifier_core::categorization::{
    self, CategoryInvalid, CategoryRefused, ChangeCategory, CreateCategory, DeleteCategory,
    ListCategories, NewCategory,
};
use serde::{Deserialize, Serialize};

use crate::categorization::rules_http::Rule;
use crate::platform::application::Application;
use crate::platform::http::{present, read_json, read_query, ApiError, Id, ProblemCode};
use crate::platform::logging::{identifier, record, Cause, Event, Field};

pub fn routes() -> Router<Application> {
    Router::new()
        .route(
            "/api/categories",
            get(list_categories).post(create_category),
        )
        .route(
            "/api/categories/{categoryId}",
            patch(change_category).delete(delete_category),
        )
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
    /// The uncategorized category: it can be renamed; its kind never changes
    /// and it is never deleted.
    is_system: bool,
    transaction_count: u32,
    rule_count: u32,
}

/// A kind the person can give: every one but the uncategorized.
#[derive(Debug, Clone, Copy, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum ChosenCategoryKind {
    Income,
    Spending,
    InternalTransfer,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CategoryInput {
    /// Without the spaces around it; unique for the person, whatever the case
    /// and the accents.
    #[cfg_attr(feature = "test-support", schema(min_length = 1, max_length = 60))]
    name: String,
    kind: ChosenCategoryKind,
    /// `true` only with kind `spending`.
    #[cfg_attr(feature = "test-support", schema(default = false))]
    #[serde(default)]
    fixed_commitment: bool,
}

/// What to change in a category; what is absent stays as it is. Its
/// transactions and its rules stay with it.
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CategoryChange {
    /// As in `CategoryInput`.
    #[cfg_attr(
        feature = "test-support",
        schema(min_length = 1, max_length = 60, nullable = false)
    )]
    #[serde(default, deserialize_with = "present")]
    name: Option<String>,
    /// Not of the uncategorized category: `409 category_protected`. One other
    /// than `spending` takes `fixed_commitment` away.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    kind: Option<ChosenCategoryKind>,
    /// `true` only when the kind, after the change, is `spending`.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    fixed_commitment: Option<bool>,
}

/// What becomes of the rules of a category that is deleted.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum RulesOfDeleted {
    /// They give the receiving category from now on, with the age they have.
    #[default]
    Move,
    Delete,
}

/// What the deletion of a category did.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CategoryDeletion {
    /// All those of the category, now in the receiving one.
    moved_transactions: u32,
    /// The rules that gave the category and give the receiving one now.
    moved_rules: u32,
    /// The rules that gave the category and were deleted, as they were, the
    /// oldest first.
    deleted_rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct CategoryDeletionQuery {
    /// Another category of the person, which receives the transactions.
    #[cfg_attr(feature = "test-support", param(value_type = String, format = "uuid"))]
    move_to: Id,
    /// `move` when absent. With the uncategorized category as `move_to` the
    /// rules are deleted whatever is asked: no rule gives it.
    #[cfg_attr(feature = "test-support", param(value_type = Option<RulesOfDeleted>, nullable = false))]
    #[serde(default)]
    rules: RulesOfDeleted,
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

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/categories",
    operation_id = "createCategory",
    tag = "categorization",
    summary = "Creates a category, without transactions or rules",
    request_body = CategoryInput,
    responses(
        (status = 201, description = "The category created", body = Category),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 409, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn create_category(
    State(application): State<Application>,
    body: Bytes,
) -> Result<(StatusCode, Json<Category>), ApiError> {
    let started = Instant::now();
    let input: CategoryInput = read_json(&body)?;
    let new = NewCategory::new(&input.name, input.kind.into(), input.fixed_commitment)?;
    let category = application
        .run(move |application, unit| {
            CreateCategory {
                categories: unit,
                current_owner: &application.current_owner,
                ids: &application.ids,
            }
            .run(new)
        })
        .await?;
    let id = identifier(&category.id, Field::Category);
    record(Event::CategoryCreated, started, [id]);
    Ok((StatusCode::CREATED, Json(category.into())))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    patch,
    path = "/categories/{categoryId}",
    operation_id = "changeCategory",
    tag = "categorization",
    summary = "Changes the name, the kind or the mark of a category, whose transactions and rules stay with it",
    params(("categoryId" = String, Path, format = "uuid")),
    request_body = CategoryChange,
    responses(
        (status = 200, description = "The category as it is now", body = Category),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 409, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn change_category(
    State(application): State<Application>,
    category_id: Result<Path<String>, PathRejection>,
    body: Bytes,
) -> Result<Json<Category>, ApiError> {
    let started = Instant::now();
    let Path(category_id) = category_id.map_err(|_| ApiError::not_found())?;
    let input: CategoryChange = read_json(&body)?;
    let change = categorization::CategoryChange::new(
        input.name.as_deref(),
        input.kind.map(ChosenCategoryKind::into),
        input.fixed_commitment,
    )?;
    let category = application
        .run(move |application, unit| {
            ChangeCategory {
                categories: unit,
                current_owner: &application.current_owner,
            }
            .run(&category_id, change)
        })
        .await?;
    let id = identifier(&category.id, Field::Category);
    record(Event::CategoryChanged, started, [id]);
    Ok(Json(category.into()))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    delete,
    path = "/categories/{categoryId}",
    operation_id = "deleteCategory",
    tag = "categorization",
    summary = "Deletes a category and moves its transactions, and its rules unless asked otherwise, to another one. Nothing is evaluated again",
    params(("categoryId" = String, Path, format = "uuid"), CategoryDeletionQuery),
    responses(
        (status = 200, description = "What the deletion did", body = CategoryDeletion),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 409, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn delete_category(
    State(application): State<Application>,
    category_id: Result<Path<String>, PathRejection>,
    query: Result<Query<CategoryDeletionQuery>, QueryRejection>,
) -> Result<Json<CategoryDeletion>, ApiError> {
    let started = Instant::now();
    let Path(category_id) = category_id.map_err(|_| ApiError::not_found())?;
    let query = read_query(query)?;
    let rules = query.rules.into();
    let receiver_id = query.move_to.0;
    // Written in the log only after a category with it was found.
    let logged_id = identifier(&category_id, Field::Category);
    let deletion = application
        .run(move |application, unit| {
            DeleteCategory {
                categories: unit,
                rules: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&category_id, &receiver_id, rules)
        })
        .await?;
    record(
        Event::CategoryDeleted,
        started,
        [
            logged_id,
            Some(Field::Moved(deletion.moved_transactions)),
            Some(Field::MovedRules(deletion.moved_rules)),
            Some(Field::DeletedRules(deletion.deleted_rules.len())),
        ],
    );
    Ok(Json(CategoryDeletion {
        moved_transactions: deletion.moved_transactions,
        moved_rules: deletion.moved_rules,
        deleted_rules: deletion.deleted_rules.into_iter().map(Rule::from).collect(),
    }))
}

impl From<RulesOfDeleted> for categorization::RulesOfDeleted {
    fn from(rules: RulesOfDeleted) -> Self {
        match rules {
            RulesOfDeleted::Move => categorization::RulesOfDeleted::Move,
            RulesOfDeleted::Delete => categorization::RulesOfDeleted::Delete,
        }
    }
}

impl From<CategoryInvalid> for ApiError {
    fn from(_: CategoryInvalid) -> Self {
        ApiError::validation_failed()
    }
}

impl From<CategoryRefused> for ApiError {
    fn from(refused: CategoryRefused) -> Self {
        match refused {
            CategoryRefused::CategoryUnknown => ApiError::not_found(),
            CategoryRefused::NameTaken => ApiError::name_taken(),
            CategoryRefused::Protected => ApiError::category_protected(),
            CategoryRefused::ReceiverInvalid => {
                ApiError::unprocessable(ProblemCode::ValidationFailed, Cause::CategoryUnknown)
            }
            CategoryRefused::Invalid(invalid) => invalid.into(),
            CategoryRefused::Store(failure) => failure.into(),
        }
    }
}

impl From<ChosenCategoryKind> for categorization::CategoryKind {
    fn from(kind: ChosenCategoryKind) -> Self {
        match kind {
            ChosenCategoryKind::Income => categorization::CategoryKind::Income,
            ChosenCategoryKind::Spending => categorization::CategoryKind::Spending,
            ChosenCategoryKind::InternalTransfer => categorization::CategoryKind::InternalTransfer,
        }
    }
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
