//! `/transactions/{id}/category` and `/rules`: the category a person chooses
//! and the rules made from it.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use bank_classifier_core::categorization::{
    self, ChangeRule, CorrectCategory, CorrectCategoryError, CountLeftOut, CreateRule, DeleteRule,
    ListRules, NewRule, PreviewRule, RuleRefused, RuleText, RuleTextInvalid,
};
use bank_classifier_core::reporting::{FindGroup, GetTransaction, SummaryFilter};
use serde::{Deserialize, Serialize};

use crate::importing::imports_http::Direction;
use crate::platform::application::Application;
use crate::platform::http::{
    default_limit, page, present, read_json, read_query, ApiError, Id, ProblemCode,
};
use crate::platform::logging::{identifier, record, Cause, Event, Field};
use crate::platform::store::UnitOfWork;
use crate::reporting::http::{Month, Transaction};

pub fn routes() -> Router<Application> {
    Router::new()
        .route(
            "/api/transactions/{transactionId}/category",
            put(correct_category),
        )
        .route("/api/rules", post(create_rule).get(list_rules))
        .route("/api/rules/preview", post(preview_rule))
        .route(
            "/api/rules/{ruleId}",
            patch(change_rule).delete(delete_rule),
        )
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CorrectionInput {
    /// The uncategorized one takes the category away: the transaction is not
    /// set by hand (source `default`), and a rule created or changed later
    /// can give it a category.
    category_id: String,
}

/// The transaction as it is now, and the rule to offer.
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
    /// characters. With a short number, the other transactions tell it from
    /// the name of the operation. It can have fewer than the 3 a rule needs.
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
    /// To preview a change of this rule: the text and the direction are
    /// evaluated in its place and at its age, so only older rules hold them
    /// back, and `applies_count` includes what it decides already. Without
    /// it, they are those of a new rule.
    #[cfg_attr(feature = "test-support", schema(format = "uuid", nullable = false))]
    #[serde(default, deserialize_with = "present")]
    rule_id: Option<String>,
    /// The group that the text comes from, as it was asked for: the answer
    /// then says how many of its transactions the rule leaves out. Unknown:
    /// `404`, and nothing is done.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    group: Option<GroupAsked>,
}

/// A group of `listGroups`, with the direction, the period and the account it
/// was listed with.
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct GroupAsked {
    #[cfg_attr(feature = "test-support", schema(value_type = String, format = "uuid"))]
    group_id: Id,
    direction: Direction,
    /// The first month, included.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    from: Option<Month>,
    /// The last month, included.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    to: Option<Month>,
    #[cfg_attr(feature = "test-support", schema(value_type = Option<String>, format = "uuid", nullable = false))]
    #[serde(default, deserialize_with = "present")]
    account_id: Option<Id>,
}

/// What a rule would do. Transactions set by hand are never counted;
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
    /// Always there with a `rule_id` and absent without it: the transactions
    /// the rule decides now and, as it would be, would not decide any more.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    released_count: Option<u32>,
    /// Always there with a `group` and absent without it: the transactions of
    /// the group whose category the rule does not decide. They have not its
    /// text, an older rule decides them (they are in `held_back` too), or
    /// they were set by hand.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    group_left_out_count: Option<u32>,
}

/// The transactions set by hand, in the category the rule had, with the text
/// and the direction it had. They stay in that category, and no rule changes
/// them.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct LeftByHand {
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    transaction_count: u32,
    /// Their different descriptions, in the order of `RulePreview`.
    #[cfg_attr(feature = "test-support", schema(min_items = 1, max_items = 5))]
    examples: Vec<RuleExample>,
}

/// A description, of those a rule would take or of those set by hand.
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
    /// The group that the text comes from, as it was asked for: the answer
    /// then says how many of its transactions the rule leaves out. Unknown:
    /// `404`, and nothing is done.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    group: Option<GroupAsked>,
}

/// What to change in a rule; what is absent stays as it is. Its age never
/// changes.
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleChange {
    #[cfg_attr(
        feature = "test-support",
        schema(min_length = 3, max_length = 100, nullable = false)
    )]
    #[serde(default, deserialize_with = "present")]
    text: Option<String>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    direction: Option<RuleDirection>,
    /// Not the uncategorized one.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(default, deserialize_with = "present")]
    category_id: Option<String>,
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
    /// After a change: of the transactions set by hand in the category the
    /// rule had, those that the rule would not put there any more. Absent
    /// when there are none, and always when the rule is created.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    left_by_hand: Option<LeftByHand>,
    /// Always there with a `group` and absent without it: the transactions of
    /// the group whose category the rule does not decide. They have not its
    /// text, an older rule decides them (they are in `held_back` too), or
    /// they were set by hand.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    group_left_out_count: Option<u32>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RulePage {
    items: Vec<Rule>,
    /// Of all the rules that match, not of the page.
    total_count: u32,
}

/// What the deletion of a rule did.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RuleDeletion {
    /// Transactions whose category changed.
    changed_count: u32,
    /// The transactions set by hand in the category the rule had. Absent when
    /// there are none.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    left_by_hand: Option<LeftByHand>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct RuleQuery {
    /// Only the rules that give this category.
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    category_id: Option<Id>,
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
    summary = "What a new or changed rule would match, take and leave with older rules. Changes nothing",
    request_body = RulePreviewInput,
    responses(
        (status = 200, description = "The counts", body = RulePreview),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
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
            let (direction, rule_id) = (input.direction.into(), input.rule_id.as_deref());
            let preview = PreviewRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&text, direction, input.category_id.as_deref(), rule_id)?;
            let group = of_group(application, unit, input.group.as_ref())?;
            let left_out = group
                .map(|ids| {
                    count_left_out(application, unit).before(&ids, &text, direction, rule_id)
                })
                .transpose()?;
            Ok::<_, ApiError>(RulePreview {
                group_left_out_count: left_out,
                ..preview.into()
            })
        })
        .await?;
    Ok(Json(preview))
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
    let (outcome, left_out) = application
        .run(move |application, unit| {
            // Before the rule, that may move them out of it.
            let group = of_group(application, unit, input.group.as_ref())?;
            let outcome = CreateRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
                clock: &application.clock,
                ids: &application.ids,
            }
            .run(&new)?;
            let rule_id = &outcome.rule.rule.id;
            let left_out = group
                .map(|ids| count_left_out(application, unit).after(&ids, rule_id))
                .transpose()?;
            Ok::<_, ApiError>((outcome, left_out))
        })
        .await?;
    record_outcome(Event::RuleCreated, started, &outcome);
    let outcome = RuleOutcome {
        group_left_out_count: left_out,
        ..outcome.into()
    };
    Ok((StatusCode::CREATED, Json(outcome)))
}

/// The transactions of the group that was sent.
fn of_group(
    application: &Application,
    unit: &UnitOfWork<'_>,
    group: Option<&GroupAsked>,
) -> Result<Option<Vec<String>>, ApiError> {
    let Some(group) = group else {
        return Ok(None);
    };
    let filter = SummaryFilter {
        account_id: group.account_id.as_ref().map(|id| id.0.clone()),
        from: group.from.map(|month| month.0),
        to: group.to.map(|month| month.0),
    };
    let found = FindGroup {
        transactions: unit,
        current_owner: &application.current_owner,
    }
    .run(&group.group_id.0, &filter, group.direction.into())?;
    found.map(Some).ok_or_else(ApiError::not_found)
}

fn count_left_out<'a>(application: &'a Application, unit: &'a UnitOfWork<'a>) -> CountLeftOut<'a> {
    CountLeftOut {
        categories: unit,
        rules: unit,
        transactions: unit,
        assignments: unit,
        current_owner: &application.current_owner,
    }
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/rules",
    operation_id = "listRules",
    tag = "categorization",
    summary = "The rules, starting ones and own, the oldest first: the order in which they win",
    params(RuleQuery),
    responses(
        (status = 200, description = "A page of the rules", body = RulePage),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_rules(
    State(application): State<Application>,
    query: Result<Query<RuleQuery>, QueryRejection>,
) -> Result<Json<RulePage>, ApiError> {
    let query = read_query(query)?;
    let page = page(query.limit, query.offset)?;
    let found = application
        .run(move |application, unit| {
            ListRules {
                rules: unit,
                current_owner: &application.current_owner,
            }
            .run(query.category_id.as_ref().map(|id| id.0.as_str()), page)
        })
        .await?;
    Ok(Json(RulePage {
        items: found.items.into_iter().map(Rule::from).collect(),
        total_count: found.total_count,
    }))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    patch,
    path = "/rules/{ruleId}",
    operation_id = "changeRule",
    tag = "categorization",
    summary = "Changes a rule, which keeps its age, and evaluates again what it decided or matches now",
    params(("ruleId" = String, Path, format = "uuid")),
    request_body = RuleChange,
    responses(
        (status = 200, description = "The rule, and what the change did", body = RuleOutcome),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn change_rule(
    State(application): State<Application>,
    rule_id: Result<Path<String>, PathRejection>,
    body: Bytes,
) -> Result<Json<RuleOutcome>, ApiError> {
    let started = Instant::now();
    let Path(rule_id) = rule_id.map_err(|_| ApiError::not_found())?;
    let input: RuleChange = read_json(&body)?;
    let change = categorization::RuleChange {
        text: input.text.as_deref().map(RuleText::new).transpose()?,
        direction: input.direction.map(RuleDirection::into),
        category_id: input.category_id,
    };
    let outcome = application
        .run(move |application, unit| {
            ChangeRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&rule_id, change)
        })
        .await?;
    record_outcome(Event::RuleChanged, started, &outcome);
    Ok(Json(outcome.into()))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    delete,
    path = "/rules/{ruleId}",
    operation_id = "deleteRule",
    tag = "categorization",
    summary = "Deletes a rule and evaluates what it decided again with the others",
    params(("ruleId" = String, Path, format = "uuid")),
    responses(
        (status = 200, description = "What the deletion did", body = RuleDeletion),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn delete_rule(
    State(application): State<Application>,
    rule_id: Result<Path<String>, PathRejection>,
) -> Result<Json<RuleDeletion>, ApiError> {
    let started = Instant::now();
    let Path(rule_id) = rule_id.map_err(|_| ApiError::not_found())?;
    // Written in the log only after a rule with it was found.
    let logged_id = identifier(&rule_id, Field::Rule);
    let deletion = application
        .run(move |application, unit| {
            DeleteRule {
                categories: unit,
                rules: unit,
                transactions: unit,
                assignments: unit,
                current_owner: &application.current_owner,
            }
            .run(&rule_id)
        })
        .await?
        .ok_or_else(ApiError::not_found)?;
    record(
        Event::RuleDeleted,
        started,
        [logged_id, Some(Field::Changed(deletion.changed_count))],
    );
    Ok(Json(RuleDeletion {
        changed_count: deletion.changed_count,
        left_by_hand: deletion.left_by_hand.map(LeftByHand::from),
    }))
}

/// The log line of a rule created or changed.
fn record_outcome(event: Event, started: Instant, outcome: &categorization::RuleOutcome) {
    let rule = &outcome.rule.rule;
    let held_back = outcome.held_back.iter().map(|held| held.transaction_count);
    record(
        event,
        started,
        [
            identifier(&rule.id, Field::Rule),
            identifier(&rule.category_id, Field::Category),
            Some(Field::Changed(outcome.changed_count)),
            Some(Field::HeldBack(held_back.sum())),
        ],
    );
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
            RuleRefused::RuleUnknown => ApiError::not_found(),
            RuleRefused::TextInvalid(invalid) => invalid.into(),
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
            examples: examples(preview.examples),
            released_count: preview.released_count,
            group_left_out_count: None,
        }
    }
}

impl From<categorization::LeftByHand> for LeftByHand {
    fn from(left: categorization::LeftByHand) -> Self {
        LeftByHand {
            transaction_count: left.transaction_count,
            examples: examples(left.examples),
        }
    }
}

fn examples(examples: Vec<categorization::Example>) -> Vec<RuleExample> {
    let example = |example: categorization::Example| RuleExample {
        description: example.description,
        count: example.count,
    };
    examples.into_iter().map(example).collect()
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

impl From<categorization::RuleSummary> for Rule {
    fn from(summary: categorization::RuleSummary) -> Self {
        let rule = summary.rule;
        Rule {
            id: rule.id,
            text: rule.text,
            direction: rule.direction.into(),
            category_id: rule.category_id,
            category_name: summary.category_name,
            origin: match rule.origin {
                categorization::RuleOrigin::Starting => RuleOrigin::Starting,
                categorization::RuleOrigin::Own => RuleOrigin::Own,
            },
            sequence: rule.sequence,
            decided_count: summary.decided_count,
        }
    }
}

impl From<categorization::RuleOutcome> for RuleOutcome {
    fn from(outcome: categorization::RuleOutcome) -> Self {
        RuleOutcome {
            rule: outcome.rule.into(),
            changed_count: outcome.changed_count,
            held_back: outcome.held_back.into_iter().map(HeldBack::from).collect(),
            left_by_hand: outcome.left_by_hand.map(LeftByHand::from),
            group_left_out_count: None,
        }
    }
}
