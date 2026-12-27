//! `/transactions/{id}/category` and `/rules`: the category a person chooses
//! and the rules made from it.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{post, put};
use axum::{Json, Router};
use bank_classifier_core::categorization::{
    self, CorrectCategory, CorrectCategoryError, CreateRule, NewRule, PreviewRule, RuleRefused,
    RuleText, RuleTextInvalid,
};
use bank_classifier_core::reporting::GetTransaction;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::application::Application;
use crate::platform::http::{read_json, ApiError, ProblemCode};
use crate::platform::logging::{self, Cause, Event, Field};
use crate::reporting::http::Transaction;

pub fn routes() -> Router<Application> {
    Router::new()
        .route(
            "/api/transactions/{transactionId}/category",
            put(correct_category),
        )
        .route("/api/rules", post(create_rule))
        .route("/api/rules/preview", post(preview_rule))
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CorrectionInput {
    category_id: String,
}

/// The transaction as it is now, set by hand, and the rule to offer.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Correction {
    transaction: Transaction,
    /// Absent when the category chosen is the uncategorized one.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    rule_proposal: Option<RuleProposal>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleProposal {
    /// The part of the description that names the place, at most 100
    /// characters. It can have fewer than the 3 a rule needs.
    text: String,
    /// The one of the transaction.
    direction: RuleDirection,
    /// All zeros when the text is too short for a rule.
    preview: RulePreview,
}

/// The transactions a rule looks at: money in, money out or both.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum RuleDirection {
    In,
    Out,
    Both,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RulePreviewInput {
    #[cfg_attr(feature = "test-support", schema(min_length = 3, max_length = 100))]
    text: String,
    direction: RuleDirection,
    /// The category of the rule, when it is known. One that no rule can give
    /// is refused as when creating the rule; it changes nothing else.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    category_id: Option<String>,
}

/// What a new rule would do. Transactions set by hand are never counted;
/// `match_count` is `applies_count` plus the counts of `held_back`.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RulePreview {
    match_count: u32,
    /// Those that no older rule matches.
    applies_count: u32,
    /// The oldest rule first.
    held_back: Vec<HeldBack>,
    /// The different descriptions counted in `applies_count`, the most
    /// numerous first and then in alphabetical order; empty when it is 0.
    #[cfg_attr(feature = "test-support", schema(max_items = 5))]
    examples: Vec<RuleExample>,
}

/// A description a rule would take.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleExample {
    description: String,
    /// Transactions with exactly this description.
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    count: u32,
}

/// Matching transactions that one older rule decides.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct HeldBack {
    /// The older rule.
    rule_id: String,
    text: String,
    category_id: String,
    category_name: String,
    transaction_count: u32,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleInput {
    /// Looked for in the descriptions, whatever the case and the accents.
    /// Without the spaces around it.
    #[cfg_attr(feature = "test-support", schema(min_length = 3, max_length = 100))]
    text: String,
    direction: RuleDirection,
    /// Not the uncategorized one.
    category_id: String,
}

/// Delivered with the product, or made by the person.
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum RuleOrigin {
    Starting,
    Own,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Rule {
    id: String,
    text: String,
    direction: RuleDirection,
    category_id: String,
    category_name: String,
    origin: RuleOrigin,
    /// The age: the lowest is the oldest, and the oldest rule wins.
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    sequence: u32,
    /// Transactions whose category comes from this rule.
    decided_count: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleOutcome {
    rule: Rule,
    /// Transactions whose category changed.
    changed_count: u32,
    /// The oldest rule first; empty when nothing is held back.
    held_back: Vec<HeldBack>,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    put,
    path = "/transactions/{transactionId}/category",
    operation_id = "correctCategory",
    tag = "categorization",
    summary = "Sets the category of a transaction by hand and proposes a rule",
    params(("transactionId" = String, Path, format = "uuid")),
    request_body = CorrectionInput,
    responses(
        (status = 200, description = "The transaction, and the rule to offer", body = Correction),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn correct_category(
    State(application): State<Application>,
    transaction_id: Result<Path<String>, PathRejection>,
    body: Bytes,
) -> Result<Json<Correction>, ApiError> {
    let started = Instant::now();
    let Path(transaction_id) = transaction_id.map_err(|_| ApiError::not_found())?;
    let input: CorrectionInput = read_json(&body)?;
    let (transaction, proposal) = application
        .run(move |application, unit| {
            let proposal = CorrectCategory {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&transaction_id, &input.category_id)?;
            let transaction = GetTransaction {
                transactions: unit,
                current_owner: &application.current_owner,
            }
            .run(&transaction_id)?
            .ok_or_else(ApiError::not_found)?;
            Ok::<_, ApiError>((transaction, proposal))
        })
        .await?;
    record(
        Event::CategoryCorrected,
        started,
        [
            identifier(&transaction.id, Field::Transaction),
            identifier(&transaction.category_id, Field::Category),
        ],
    );
    Ok(Json(Correction {
        transaction: transaction.into(),
        rule_proposal: proposal.map(RuleProposal::from),
    }))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/rules/preview",
    operation_id = "previewRule",
    tag = "categorization",
    summary = "What a new rule would match, take and leave with older rules. Changes nothing",
    request_body = RulePreviewInput,
    responses(
        (status = 200, description = "The counts", body = RulePreview),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn preview_rule(
    State(application): State<Application>,
    body: Bytes,
) -> Result<Json<RulePreview>, ApiError> {
    let input: RulePreviewInput = read_json(&body)?;
    let text = RuleText::new(&input.text)?;
    let preview = application
        .run(move |application, unit| {
            PreviewRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&text, input.direction.into(), input.category_id.as_deref())
        })
        .await?;
    Ok(Json(preview.into()))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/rules",
    operation_id = "createRule",
    tag = "categorization",
    summary = "Creates a rule, the newest, and applies it to what was not set by hand",
    request_body = RuleInput,
    responses(
        (status = 201, description = "The rule, and what it changed", body = RuleOutcome),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn create_rule(
    State(application): State<Application>,
    body: Bytes,
) -> Result<(StatusCode, Json<RuleOutcome>), ApiError> {
    let started = Instant::now();
    let input: RuleInput = read_json(&body)?;
    let new = NewRule {
        text: RuleText::new(&input.text)?,
        direction: input.direction.into(),
        category_id: input.category_id,
    };
    let outcome = application
        .run(move |application, unit| {
            CreateRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
                clock: &application.clock,
                ids: &application.ids,
            }
            .run(&new)
        })
        .await?;
    let held_back = outcome.held_back.iter().map(|held| held.transaction_count);
    record(
        Event::RuleCreated,
        started,
        [
            identifier(&outcome.rule.id, Field::Rule),
            identifier(&outcome.rule.category_id, Field::Category),
            Some(Field::Changed(outcome.changed_count)),
            Some(Field::HeldBack(held_back.sum())),
        ],
    );
    Ok((StatusCode::CREATED, Json(outcome.into())))
}

/// The log line of a change that is kept: identifiers, counts and duration,
/// never a description or the text of a rule.
fn record<const COUNT: usize>(event: Event, started: Instant, fields: [Option<Field>; COUNT]) {
    let duration = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let fields: Vec<_> = fields
        .into_iter()
        .flatten()
        .chain([Field::DurationMs(duration)])
        .collect();
    logging::log(event, &fields);
}

fn identifier(id: &str, field: fn(Uuid) -> Field) -> Option<Field> {
    Uuid::parse_str(id).ok().map(field)
}

impl From<CorrectCategoryError> for ApiError {
    fn from(error: CorrectCategoryError) -> Self {
        match error {
            CorrectCategoryError::TransactionUnknown | CorrectCategoryError::CategoryUnknown => {
                ApiError::not_found()
            }
            CorrectCategoryError::Store(failure) => failure.into(),
        }
    }
}

impl From<RuleRefused> for ApiError {
    fn from(refused: RuleRefused) -> Self {
        match refused {
            RuleRefused::CategoryUncategorized => ApiError::validation_failed(),
            RuleRefused::CategoryUnknown => {
                ApiError::unprocessable(ProblemCode::ValidationFailed, Cause::CategoryUnknown)
            }
            RuleRefused::Store(failure) => failure.into(),
        }
    }
}

impl From<RuleTextInvalid> for ApiError {
    fn from(invalid: RuleTextInvalid) -> Self {
        match invalid {
            RuleTextInvalid::TooShort => {
                ApiError::unprocessable(ProblemCode::RuleTextTooShort, Cause::RuleTextTooShort)
            }
            RuleTextInvalid::TooLong
            | RuleTextInvalid::ControlCharacter
            | RuleTextInvalid::OnlyPunctuation => ApiError::validation_failed(),
        }
    }
}

impl From<RuleDirection> for categorization::RuleDirection {
    fn from(direction: RuleDirection) -> Self {
        match direction {
            RuleDirection::In => categorization::RuleDirection::In,
            RuleDirection::Out => categorization::RuleDirection::Out,
            RuleDirection::Both => categorization::RuleDirection::Both,
        }
    }
}

impl From<categorization::RuleDirection> for RuleDirection {
    fn from(direction: categorization::RuleDirection) -> Self {
        match direction {
            categorization::RuleDirection::In => RuleDirection::In,
            categorization::RuleDirection::Out => RuleDirection::Out,
            categorization::RuleDirection::Both => RuleDirection::Both,
        }
    }
}

impl From<categorization::RuleProposal> for RuleProposal {
    fn from(proposal: categorization::RuleProposal) -> Self {
        RuleProposal {
            text: proposal.text,
            direction: proposal.direction.into(),
            preview: proposal.preview.into(),
        }
    }
}

impl From<categorization::RulePreview> for RulePreview {
    fn from(preview: categorization::RulePreview) -> Self {
        RulePreview {
            match_count: preview.match_count,
            applies_count: preview.applies_count,
            held_back: preview.held_back.into_iter().map(HeldBack::from).collect(),
            examples: preview
                .examples
                .into_iter()
                .map(|example| RuleExample {
                    description: example.description,
                    count: example.count,
                })
                .collect(),
        }
    }
}

impl From<categorization::HeldBack> for HeldBack {
    fn from(held_back: categorization::HeldBack) -> Self {
        HeldBack {
            rule_id: held_back.rule_id,
            text: held_back.text,
            category_id: held_back.category_id,
            category_name: held_back.category_name,
            transaction_count: held_back.transaction_count,
        }
    }
}

impl From<categorization::RuleOutcome> for RuleOutcome {
    fn from(outcome: categorization::RuleOutcome) -> Self {
        let rule = outcome.rule;
        RuleOutcome {
            rule: Rule {
                id: rule.id,
                text: rule.text,
                direction: rule.direction.into(),
                category_id: rule.category_id,
                category_name: outcome.category_name,
                origin: match rule.origin {
                    categorization::RuleOrigin::Starting => RuleOrigin::Starting,
                    categorization::RuleOrigin::Own => RuleOrigin::Own,
                },
                sequence: rule.sequence,
                decided_count: outcome.decided_count,
            },
            changed_count: outcome.changed_count,
            held_back: outcome.held_back.into_iter().map(HeldBack::from).collect(),
        }
    }
}
