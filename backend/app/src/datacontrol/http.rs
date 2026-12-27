//! `/settings/storage` and `/data/deletion`.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use bank_classifier_core::categorization::LoadStartingDataError;
use bank_classifier_core::datacontrol::DeleteAllData;
use serde::{Deserialize, Serialize};

use crate::categorization::purge::start_again;
use crate::platform::application::Application;
use crate::platform::files::open_to_others;
use crate::platform::http::{read_json, ApiError};
use crate::platform::logging::{log, record, Cause, Event, Field};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/settings/storage", get(get_storage_location))
        .route("/api/data/deletion", post(delete_all_data))
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct StorageLocation {
    /// The full path of the folder where all the data is.
    location: String,
    /// Whether other accounts of the computer can read or write in it now.
    /// Always false on a system where the product does not check it.
    folder_readable_by_others: bool,
}

/// `true`, and nothing else.
#[derive(Debug, Deserialize)]
#[serde(try_from = "bool")]
pub struct Confirmation;

impl TryFrom<bool> for Confirmation {
    type Error = &'static str;

    fn try_from(confirmed: bool) -> Result<Self, Self::Error> {
        confirmed.then_some(Confirmation).ok_or("not confirmed")
    }
}

#[cfg(feature = "test-support")]
impl utoipa::PartialSchema for Confirmation {
    fn schema() -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        utoipa::openapi::ObjectBuilder::new()
            .schema_type(utoipa::openapi::schema::Type::Boolean)
            .enum_values(Some([true]))
            .into()
    }
}

#[cfg(feature = "test-support")]
impl utoipa::ToSchema for Confirmation {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct DataDeletion {
    #[expect(dead_code, reason = "a body without it is refused while it is read")]
    confirmed: Confirmation,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/settings/storage",
    operation_id = "getStorageLocation",
    tag = "datacontrol",
    summary = "Where the data is",
    responses(
        (status = 200, description = "The folder", body = StorageLocation),
        (status = 401, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn get_storage_location(
    State(application): State<Application>,
) -> Result<Json<StorageLocation>, ApiError> {
    let folder = application.store.folder();
    Ok(Json(StorageLocation {
        location: folder.display().to_string(),
        folder_readable_by_others: open_to_others(folder)
            .map_err(|_| ApiError::unexpected(Cause::DataFolderUnavailable))?,
    }))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/data/deletion",
    operation_id = "deleteAllData",
    tag = "datacontrol",
    summary = "Removes everything of the person for good, and loads the starting categories and rules of this version again",
    request_body = DataDeletion,
    responses(
        (status = 204, description = "The product is as on the first start"),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn delete_all_data(
    State(application): State<Application>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let started = Instant::now();
    let _: DataDeletion = read_json(&body)?;
    let removed = application
        .run(|application, unit| {
            unit.ask_to_rewrite()?;
            DeleteAllData {
                accounts: unit,
                categories: &start_again(application, unit),
                current_owner: &application.current_owner,
            }
            .run()
            .map_err(|error| match error {
                LoadStartingDataError::Store(failure) => failure.into(),
                LoadStartingDataError::Data(_) => ApiError::unexpected(Cause::StartingDataInvalid),
            })
        })
        .await?;
    // Everything is gone from here on, so the answer says so. A store that
    // could not be rewritten now is rewritten by the next start.
    if let Err(failure) = application.rewrite_store().await {
        log(Event::Warning, &[Field::Cause(failure.into())]);
    }
    record(
        Event::AllDataDeleted,
        started,
        [Some(Field::Removed(removed))],
    );
    Ok(StatusCode::NO_CONTENT)
}
