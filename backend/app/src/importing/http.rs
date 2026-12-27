//! `/accounts`: the account entries of the person.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use bank_classifier_core::importing::{
    self, CreateAccount, CreateAccountError, DeleteAccount, ListAccounts,
};
use serde::{Deserialize, Serialize};

use super::history_http::RemovedCount;
use crate::platform::application::{date_text, Application};
use crate::platform::http::{read_json, ApiError};
use crate::platform::logging::{identifier, record, Event, Field};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/accounts", get(list_accounts).post(create_account))
        .route("/api/accounts/{account_id}", delete(delete_account))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Checking,
    CreditCard,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct AccountInput {
    /// Without the spaces around it; unique for the person, whatever the case
    /// and the accents.
    #[cfg_attr(feature = "test-support", schema(min_length = 1, max_length = 80))]
    name: String,
    #[serde(rename = "type")]
    account_type: AccountType,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Account {
    id: String,
    name: String,
    #[serde(rename = "type")]
    account_type: AccountType,
    /// Whether the way to read the account's statement files is remembered.
    has_mapping: bool,
    transaction_count: u32,
    /// Of the oldest movement of the account; absent when it has none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    first_movement_date: Option<String>,
    /// Of the newest movement of the account; absent when it has none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_movement_date: Option<String>,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/accounts",
    operation_id = "listAccounts",
    tag = "importing",
    summary = "The person's accounts, by name",
    responses(
        (status = 200, description = "The accounts", body = Vec<Account>),
        (status = 401, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_accounts(
    State(application): State<Application>,
) -> Result<Json<Vec<Account>>, ApiError> {
    let accounts = application
        .run(|application, unit| {
            ListAccounts {
                accounts: unit,
                current_owner: &application.current_owner,
            }
            .run()
        })
        .await?;
    Ok(Json(accounts.into_iter().map(Account::from).collect()))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/accounts",
    operation_id = "createAccount",
    tag = "importing",
    summary = "Creates an account entry",
    request_body = AccountInput,
    responses(
        (status = 201, description = "The account created", body = Account),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 409, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn create_account(
    State(application): State<Application>,
    body: Bytes,
) -> Result<(StatusCode, Json<Account>), ApiError> {
    let input: AccountInput = read_json(&body)?;
    let account = application
        .run(move |application, unit| {
            CreateAccount {
                accounts: unit,
                current_owner: &application.current_owner,
                clock: &application.clock,
                ids: &application.ids,
            }
            .run(&input.name, input.account_type.into())
        })
        .await?;
    Ok((StatusCode::CREATED, Json(account.into())))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    delete,
    path = "/accounts/{accountId}",
    operation_id = "deleteAccount",
    tag = "importing",
    summary = "Removes an account for good, with its remembered mapping, its imports and their transactions. Categories and rules stay",
    params(("accountId" = String, Path, format = "uuid")),
    responses(
        (status = 200, description = "How many transactions were removed", body = RemovedCount),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn delete_account(
    State(application): State<Application>,
    account_id: Result<Path<String>, PathRejection>,
) -> Result<Json<RemovedCount>, ApiError> {
    let started = Instant::now();
    let Path(account_id) = account_id.map_err(|_| ApiError::not_found())?;
    // Written in the log only after an account with it was found.
    let logged_id = identifier(&account_id, Field::Account);
    let removed_transactions = application
        .run(move |application, unit| {
            DeleteAccount {
                accounts: unit,
                current_owner: &application.current_owner,
            }
            .run(&account_id)
        })
        .await?
        .ok_or_else(ApiError::not_found)?;
    record(
        Event::AccountDeleted,
        started,
        [logged_id, Some(Field::Removed(removed_transactions))],
    );
    Ok(Json(RemovedCount {
        removed_transactions,
    }))
}

impl From<CreateAccountError> for ApiError {
    fn from(error: CreateAccountError) -> Self {
        match error {
            CreateAccountError::NameInvalid(_) => ApiError::validation_failed(),
            CreateAccountError::NameTaken => ApiError::name_taken(),
            CreateAccountError::Store(failure) => failure.into(),
        }
    }
}

impl From<importing::AccountSummary> for Account {
    fn from(account: importing::AccountSummary) -> Self {
        let (first, last) = account.movement_dates.unzip();
        Account {
            id: account.id,
            name: account.name,
            account_type: account.account_type.into(),
            has_mapping: account.has_mapping,
            transaction_count: account.transaction_count,
            first_movement_date: first.map(date_text),
            last_movement_date: last.map(date_text),
        }
    }
}

impl From<AccountType> for importing::AccountType {
    fn from(account_type: AccountType) -> Self {
        match account_type {
            AccountType::Checking => importing::AccountType::Checking,
            AccountType::CreditCard => importing::AccountType::CreditCard,
        }
    }
}

impl From<importing::AccountType> for AccountType {
    fn from(account_type: importing::AccountType) -> Self {
        match account_type {
            importing::AccountType::Checking => AccountType::Checking,
            importing::AccountType::CreditCard => AccountType::CreditCard,
        }
    }
}
