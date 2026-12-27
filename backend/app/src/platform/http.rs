//! The HTTP adapter of the platform: the router, the two foundation
//! endpoints and the single error format.

use std::future::{poll_fn, Future};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;
use std::time::Instant;

use axum::extract::rejection::QueryRejection;
use axum::extract::{MatchedPath, Query, Request, State};
use axum::http::header::{
    HeaderName, HeaderValue, CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::Page;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use super::application::Application;
use super::interface;
use super::logging::{self, Cause, Event, Field, Route};
use super::protection::{self, Guard};
use crate::{categorization, datacontrol, importing, reporting};

const CONTENT_SECURITY_POLICY_VALUE: &str = "default-src 'none'; script-src 'self'; \
    style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; \
    base-uri 'none'; form-action 'self'; frame-ancestors 'none'";
const CROSS_ORIGIN_RESOURCE_POLICY: HeaderName =
    HeaderName::from_static("cross-origin-resource-policy");

/// The stable codes the interface translates. Later specs add theirs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum ProblemCode {
    SessionRequired,
    RequestRefused,
    NotFound,
    ValidationFailed,
    NameTaken,
    CategoryProtected,
    FileTooLarge,
    FileNotReadable,
    FileTypeNotAccepted,
    HeaderMissing,
    LayoutChanged,
    MappingRequired,
    MappingInvalid,
    DebitCreditColumns,
    NoReadableRows,
    MoneyInUnconfirmed,
    SignRequired,
    FoundInOtherAccount,
    RuleTextTooShort,
    UnexpectedError,
}

/// An error, as `application/problem+json` (RFC 9457). The server sends no
/// interface text: `title` is the HTTP reason phrase, `code` is what the
/// interface translates.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Problem {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    status: u16,
    code: ProblemCode,
}

/// Builds an error response. The cause travels with the response so the
/// request log can name it.
pub fn problem(status: StatusCode, code: ProblemCode, cause: Cause) -> Response {
    let body = Problem {
        kind: "about:blank",
        title: status.canonical_reason().unwrap_or("Error"),
        status: status.as_u16(),
        code,
    };
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response.extensions_mut().insert(cause);
    response
}

/// Why a request of a context was not done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiError {
    status: StatusCode,
    code: ProblemCode,
    cause: Cause,
}

impl ApiError {
    pub fn validation_failed() -> Self {
        ApiError::unprocessable(ProblemCode::ValidationFailed, Cause::ValidationFailed)
    }

    /// What was sent is understood and cannot be accepted.
    pub fn unprocessable(code: ProblemCode, cause: Cause) -> Self {
        ApiError {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code,
            cause,
        }
    }

    pub fn file_too_large(cause: Cause) -> Self {
        ApiError {
            status: StatusCode::PAYLOAD_TOO_LARGE,
            code: ProblemCode::FileTooLarge,
            cause,
        }
    }

    pub fn not_found() -> Self {
        ApiError {
            status: StatusCode::NOT_FOUND,
            code: ProblemCode::NotFound,
            cause: Cause::NotFound,
        }
    }

    /// Why, for the log.
    pub fn cause(&self) -> Cause {
        self.cause
    }

    pub fn name_taken() -> Self {
        ApiError::conflict(ProblemCode::NameTaken, Cause::NameTaken)
    }

    /// The uncategorized category is not deleted and its kind stays.
    pub fn category_protected() -> Self {
        ApiError::conflict(ProblemCode::CategoryProtected, Cause::CategoryProtected)
    }

    /// What was sent cannot be done as things are.
    pub fn conflict(code: ProblemCode, cause: Cause) -> Self {
        ApiError {
            status: StatusCode::CONFLICT,
            code,
            cause,
        }
    }

    /// A failure the person can do nothing about; the cause is for the log
    /// only.
    pub fn unexpected(cause: Cause) -> Self {
        ApiError {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: ProblemCode::UnexpectedError,
            cause,
        }
    }
}

impl From<StoreFailure> for ApiError {
    fn from(failure: StoreFailure) -> Self {
        ApiError::unexpected(failure.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        problem(self.status, self.code, self.cause)
    }
}

/// Reads a JSON body; anything that is not what the contract says is refused
/// in the same way, without telling the library's message.
pub fn read_json<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    // The library also reads the members of an object from a list of values.
    if !body.trim_ascii_start().starts_with(b"{") {
        return Err(ApiError::validation_failed());
    }
    serde_json::from_slice(body).map_err(|_| ApiError::validation_failed())
}

/// Reads the parameters of an address; one that is not what the contract says,
/// repeated or unknown is refused in the same way.
pub fn read_query<T>(query: Result<Query<T>, QueryRejection>) -> Result<T, ApiError> {
    query
        .map(|Query(parameters)| parameters)
        .map_err(|_| ApiError::validation_failed())
}

/// How many items of a list are sent when the request does not say.
pub fn default_limit() -> u32 {
    50
}

const MAX_LIMIT: u32 = 200;

/// The piece of a list that is asked for, within the bounds of the contract.
pub fn page(limit: u32, offset: u32) -> Result<Page, ApiError> {
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(ApiError::validation_failed());
    }
    Ok(Page { limit, offset })
}

/// Reads an optional member of a body that, when it is there, has a value:
/// `null` is refused instead of being read as absent.
pub fn present<'de, T, D>(value: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(value).map(Some)
}

/// An identifier in an address, written as the store keeps it.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct Id(pub String);

impl TryFrom<String> for Id {
    type Error = uuid::Error;

    fn try_from(text: String) -> Result<Self, uuid::Error> {
        Uuid::parse_str(&text).map(|id| Id(id.to_string()))
    }
}

pub fn not_found() -> Response {
    ApiError::not_found().into_response()
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Ok,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Health {
    status: HealthStatus,
}

/// Answers "up" and nothing else, once the store has answered; the only
/// `/api` route open without the start-up token.
#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/health",
    operation_id = "getHealth",
    tag = "platform",
    summary = "Answers whether the process and its store are up; the only route open without the start-up token",
    security(()),
    responses(
        (status = 200, description = "The process and its store are up", body = Health),
        (status = 503, response = super::contract::ProblemResponse)
    )
))]
pub async fn health(State(application): State<Application>) -> Result<Json<Health>, ApiError> {
    application
        .check_store()
        .await
        .map_err(|failure| ApiError {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: ProblemCode::UnexpectedError,
            cause: failure.into(),
        })?;
    Ok(Json(Health {
        status: HealthStatus::Ok,
    }))
}

/// Reaching this handler means the request protection accepted the token.
#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/session",
    operation_id = "checkSession",
    tag = "platform",
    summary = "Answers whether the start-up token sent is valid; the interface calls it once when it loads",
    responses(
        (status = 204, description = "The token is valid"),
        (status = 401, response = super::contract::ProblemResponse)
    )
))]
pub async fn session() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// The whole application: routes, then the request protection, then the
/// response headers and the request log around everything. `extra` is empty
/// in the product; tests add routes there, behind the same layers.
pub fn router(guard: Guard, application: Application, extra: Router) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/session", get(session))
        .merge(importing::http::routes())
        .merge(importing::imports_http::routes())
        .merge(importing::history_http::routes())
        .merge(categorization::http::routes())
        .merge(categorization::rules_http::routes())
        .merge(reporting::http::routes())
        .merge(datacontrol::http::routes())
        .with_state(application)
        .merge(extra)
        .method_not_allowed_fallback(api_not_found)
        .route_layer(middleware::from_fn(remember_route))
        .fallback(unmatched)
        .layer(middleware::from_fn_with_state(
            Arc::new(guard),
            protection::protect,
        ))
        .layer(middleware::from_fn(finish_response))
}

async fn api_not_found() -> Response {
    not_found()
}

/// Unknown `/api` paths are errors; every other path is a screen address of
/// the interface.
async fn unmatched(request: Request) -> Response {
    if protection::is_api_path(request.uri().path()) {
        return not_found();
    }
    let mut response = interface::serve(request.method(), request.uri().path());
    response.extensions_mut().insert(Route::Interface);
    response
}

/// The answer of `work`, or `500 unexpected_error` when it panics. The panic
/// hook has already written where; the text of the panic goes nowhere.
async fn contain_panic(work: impl Future<Output = Response>) -> Response {
    let mut work = pin!(work);
    poll_fn(|context| {
        // After a panic `work` is only dropped, never polled again.
        match catch_unwind(AssertUnwindSafe(|| work.as_mut().poll(context))) {
            Ok(progress) => progress,
            Err(_) => Poll::Ready(ApiError::unexpected(Cause::HandlerPanicked).into_response()),
        }
    })
    .await
}

/// Hands the matched route template to the request log, after a panic too.
async fn remember_route(matched: MatchedPath, request: Request, next: Next) -> Response {
    let mut response = contain_panic(next.run(request)).await;
    response.extensions_mut().insert(Route::Template(matched));
    response
}

/// Adds the headers every response carries and writes the request log line:
/// method, route template, status, duration and cause — never the raw path.
async fn finish_response(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = logging::Method::of(request.method());
    let is_api = protection::is_api_path(request.uri().path());

    let mut response = contain_panic(next.run(request)).await;

    let headers = response.headers_mut();
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(
        CROSS_ORIGIN_RESOURCE_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY_VALUE),
    );
    if is_api {
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }

    let route = response
        .extensions()
        .get::<Route>()
        .cloned()
        .unwrap_or(Route::Unmatched);
    let mut fields = vec![
        Field::Method(method),
        Field::Route(route),
        Field::Status(response.status().as_u16()),
        Field::DurationMs(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)),
    ];
    if let Some(cause) = response.extensions().get::<Cause>() {
        fields.push(Field::Cause(*cause));
    }
    logging::log(Event::Request, &fields);
    response
}
