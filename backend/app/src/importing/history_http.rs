//! `/imports`, once they are stored: the history, and removing one of them.

use std::time::Instant;

use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use bank_classifier_core::importing::{DeleteImport, ListImports};
use serde::{Deserialize, Serialize};

use super::imports_http::Import;
use crate::platform::application::Application;
use crate::platform::http::{default_limit, page, read_query, ApiError};
use crate::platform::logging::{identifier, record, Event, Field};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/imports", get(list_imports))
        .route("/api/imports/{importId}", delete(delete_import))
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct ImportQuery {
    #[cfg_attr(
        feature = "test-support",
        param(minimum = 1, maximum = 200, default = 50)
    )]
    #[serde(default = "default_limit")]
    limit: u32,
    #[cfg_attr(feature = "test-support", param(default = 0))]
    #[serde(default)]
    offset: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct ImportPage {
    items: Vec<Import>,
    /// Of all the imports, not of the page.
    total_count: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RemovedCount {
    pub removed_transactions: u32,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/imports",
    operation_id = "listImports",
    tag = "importing",
    summary = "The files imported, the newest first, one that added nothing included",
    params(ImportQuery),
    responses(
        (status = 200, description = "A page of the imports", body = ImportPage),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_imports(
    State(application): State<Application>,
    query: Result<Query<ImportQuery>, QueryRejection>,
) -> Result<Json<ImportPage>, ApiError> {
    let query = read_query(query)?;
    let page = page(query.limit, query.offset)?;
    let found = application
        .run(move |application, unit| {
            ListImports {
                imports: unit,
                current_owner: &application.current_owner,
            }
            .run(page)
        })
        .await?;
    Ok(Json(ImportPage {
        items: found.items.into_iter().map(Import::from).collect(),
        total_count: found.total_count,
    }))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    delete,
    path = "/imports/{importId}",
    operation_id = "deleteImport",
    tag = "importing",
    summary = "Removes an import and its transactions for good. Rules stay",
    params(("importId" = String, Path, format = "uuid")),
    responses(
        (status = 200, description = "How many transactions were removed", body = RemovedCount),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn delete_import(
    State(application): State<Application>,
    import_id: Result<Path<String>, PathRejection>,
) -> Result<Json<RemovedCount>, ApiError> {
    let started = Instant::now();
    let Path(import_id) = import_id.map_err(|_| ApiError::not_found())?;
    // Written in the log only after an import with it was found.
    let logged_id = identifier(&import_id, Field::Import);
    let removed_transactions = application
        .run(move |application, unit| {
            DeleteImport {
                accounts: unit,
                imports: unit,
                current_owner: &application.current_owner,
            }
            .run(&import_id)
        })
        .await?
        .ok_or_else(ApiError::not_found)?;
    record(
        Event::ImportDeleted,
        started,
        [logged_id, Some(Field::Removed(removed_transactions))],
    );
    Ok(Json(RemovedCount {
        removed_transactions,
    }))
}
