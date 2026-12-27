//! `/transactions` and `/reports`: what was imported, with its category, and
//! the figures calculated from it.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use bank_classifier_core::reporting::{
    self, EvolutionError, GetEvolution, GetSummary, ListGroups, ListMonthsWithData,
    ListTransactions, SummaryFilter, TransactionFilter,
};
use bank_classifier_core::shared::{self, MonthUnreadable};
use serde::{Deserialize, Serialize};

use crate::categorization::http::CategoryKind;
use crate::categorization::starting_data;
use crate::importing::http::AccountType;
use crate::importing::imports_http::Direction;
use crate::platform::application::{date_text, Application};
use crate::platform::http::{default_limit, page, read_query, ApiError, Id};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/transactions", get(list_transactions))
        .route("/api/reports/months", get(list_months_with_data))
        .route("/api/reports/summary", get(get_summary))
        .route("/api/reports/evolution", get(get_evolution))
        .route("/api/reports/groups", get(list_groups))
}

/// A calendar month, `YYYY-MM`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::ToSchema),
    schema(value_type = String, pattern = r"^\d{4}-(0[1-9]|1[0-2])$")
)]
#[serde(try_from = "String", into = "String")]
pub struct Month(pub(crate) shared::Month);

impl TryFrom<String> for Month {
    type Error = MonthUnreadable;

    fn try_from(text: String) -> Result<Self, MonthUnreadable> {
        text.parse().map(Month)
    }
}

impl From<Month> for String {
    fn from(month: Month) -> Self {
        month.0.to_string()
    }
}

/// The transactions behind a total: `income` is income categories and
/// uncategorized money in, `spending` is spending categories and uncategorized
/// money out, `counted` is both.
#[derive(Debug, Clone, Copy, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum CountedAs {
    Income,
    Spending,
    Counted,
    InternalTransfer,
}

/// The order of the list. `most_repeated` puts together the transactions with
/// the same rule text and the same direction, the largest set first; inside a
/// set, the newest movement first.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum TransactionOrder {
    #[default]
    Newest,
    MostRepeated,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct TransactionQuery {
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    account_id: Option<Id>,
    /// The first month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    from: Option<Month>,
    /// The last month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    to: Option<Month>,
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    category_id: Option<Id>,
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    direction: Option<Direction>,
    /// Of the category of the transaction.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    fixed_commitment: Option<bool>,
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    counted_as: Option<CountedAs>,
    /// The id of any transaction, such as `group_id` of a `Group`: only the
    /// transactions of the same place, whatever numbers their descriptions
    /// have. Unknown: `404`.
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    group_id: Option<Id>,
    /// `newest` when absent.
    #[cfg_attr(feature = "test-support", param(value_type = Option<TransactionOrder>, nullable = false))]
    #[serde(default)]
    order: TransactionOrder,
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

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct SummaryQuery {
    /// The first month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    from: Option<Month>,
    /// The last month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    to: Option<Month>,
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    account_id: Option<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct MonthsQuery {
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    account_id: Option<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct EvolutionQuery {
    /// The first month, included. When absent, eleven months before the last
    /// one or, when it is later, the earliest month with data.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    from: Option<Month>,
    /// The last month, included: 60 months at most. When absent, the most
    /// recent month with data.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    to: Option<Month>,
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    account_id: Option<Id>,
    /// Of kind income or spending; another one is refused. It does not change
    /// the range.
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    category_id: Option<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::IntoParams),
    into_params(parameter_in = Query)
)]
#[serde(deny_unknown_fields)]
pub struct GroupQuery {
    /// Money out or money in: a place with both has a group in each.
    direction: Direction,
    /// The first month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    from: Option<Month>,
    /// The last month, included.
    #[cfg_attr(feature = "test-support", param(nullable = false))]
    to: Option<Month>,
    #[cfg_attr(feature = "test-support", param(value_type = Option<String>, format = "uuid", nullable = false))]
    account_id: Option<Id>,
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

/// What gave a transaction its category: the person, a rule or nothing.
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AssignmentSource {
    Manual,
    Rule,
    Default,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Transaction {
    id: String,
    account_id: String,
    account_name: String,
    import_id: String,
    #[cfg_attr(feature = "test-support", schema(format = Date))]
    movement_date: String,
    description: String,
    /// Negative is money out.
    amount_cents: i64,
    direction: Direction,
    category_id: String,
    category_name: String,
    category_kind: CategoryKind,
    source: AssignmentSource,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct TransactionPage {
    items: Vec<Transaction>,
    /// Of all the transactions that match, not of the page.
    total_count: u32,
    /// Of all the transactions that match, not of the page.
    sum_cents: i64,
}

/// One line of a side. The uncategorized category has a line on each side
/// where it has transactions: money in as income, money out as spending.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct CategoryTotal {
    category_id: String,
    category_name: String,
    category_kind: CategoryKind,
    /// Positive on both sides; negative only when refunds are more than the
    /// spending, or the like on the income side.
    total_cents: i64,
    /// Share of the total of the side. The shares of a side add up to exactly
    /// 10000; when the total of the side is zero, all are 0.
    share_basis_points: i64,
    transaction_count: u32,
    fixed_commitment: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct MovementTotals {
    transaction_count: u32,
    in_cents: i64,
    /// As a positive amount.
    out_cents: i64,
}

/// Payments of a card, made from checking accounts, that have no other side on
/// any credit card account: the purchases they paid may not be here. Those of
/// the last days of the cards are left out, because their other side can still
/// come. The three fields of the card come together, and only when there is no
/// doubt that the payments are of it: it is the only credit card account and
/// all of them are older than its first movement.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct OlderCardPayments {
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    card_account_id: Option<String>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    card_account_name: Option<String>,
    /// Of the first movement of the card, whatever the period asked.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    card_first_movement_date: Option<String>,
    /// Of the period and the account asked. With a credit card account asked,
    /// of every checking account.
    transaction_count: u32,
    /// As a positive amount.
    total_cents: i64,
}

/// An account whose movements end before those of the others, so that the
/// months from `in_doubt_from` on can look complete and not be.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct AccountBehind {
    account_id: String,
    account_name: String,
    account_type: AccountType,
    /// Of the account, whatever the period asked.
    #[cfg_attr(feature = "test-support", schema(format = Date))]
    last_movement_date: String,
    /// The first month that may be incomplete: that of the last movement or
    /// the one after. So may every later one, to the last month with data of
    /// all the accounts.
    in_doubt_from: Month,
    /// Of the latest payment of a card that proves that its statement is old:
    /// made after the last movement of the card, 15 days or more before the
    /// last one of the checking accounts, and without its other side on any
    /// card. Absent without one, and for a checking account.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    unmatched_payment_date: Option<String>,
}

/// The transactions of one place: those whose descriptions differ only in case,
/// accents, spaces and numbers. A mobile number and the entity of a payment of
/// services tell places apart when no name comes after them.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Group {
    /// Opaque: the id of its most recent transaction. `listTransactions`
    /// takes it as `group_id`.
    group_id: String,
    /// The description of that transaction without its numbers.
    name: String,
    /// The text to propose for a rule for the same direction, out of the
    /// description of that transaction: `name` would not match. It is the
    /// first name after the operation that is in every transaction of the
    /// place, in every account and month, and can take others too. When only
    /// the name of an operation, or one of three letters, is in all of them, a
    /// text that leaves some out. It can be too short for a rule.
    rule_text: String,
    transaction_count: u32,
    /// As a positive amount.
    total_cents: i64,
    /// The total divided by the count, half a cent rounded up.
    average_cents: i64,
    /// Of the category of all its transactions; absent, with `category_name`,
    /// when they are in more than one.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_id: Option<String>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct GroupPage {
    /// The largest total first, then by name.
    items: Vec<Group>,
    /// Of all the groups that match, not of the page.
    total_count: u32,
}

/// Internal transfers are in no total. What is uncategorized is in the totals,
/// and is told apart too.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Summary {
    /// As it was asked.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<Month>,
    /// As it was asked.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<Month>,
    /// Of the oldest transaction in scope, internal transfers included; absent
    /// when there is none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    first_movement_date: Option<String>,
    /// Of the newest transaction in scope, internal transfers included; absent
    /// when there is none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_movement_date: Option<String>,
    income_cents: i64,
    /// As a positive amount.
    spending_cents: i64,
    /// Income minus spending.
    balance_cents: i64,
    /// Only categories with transactions, the largest total first.
    income_by_category: Vec<CategoryTotal>,
    /// Only categories with transactions, the largest total first.
    spending_by_category: Vec<CategoryTotal>,
    fixed_commitments_cents: i64,
    other_spending_cents: i64,
    /// Absent when income is zero.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    fixed_commitments_share_of_income_basis_points: Option<i64>,
    internal_transfers: MovementTotals,
    /// Only when there are any.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    older_card_payments: Option<OlderCardPayments>,
    /// Those with a month in doubt up to the end of the period asked. Empty
    /// when there are none and when an account is asked.
    accounts_behind: Vec<AccountBehind>,
    uncategorized: MovementTotals,
    /// The groups with the highest total of money out, internal transfers
    /// apart, the largest first, then by name. The list behind one has its
    /// `group_id`, `direction=out` and `counted_as=counted`.
    #[cfg_attr(feature = "test-support", schema(max_items = 10))]
    top_spending_groups: Vec<Group>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct MonthsWithData {
    /// Those with at least one transaction of any kind, the newest first.
    months: Vec<Month>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Evolution {
    /// As it was asked.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_id: Option<String>,
    /// Of the oldest transaction in the range and account, internal transfers
    /// included; absent when there is none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    first_movement_date: Option<String>,
    /// Of the newest transaction in the range and account, internal transfers
    /// included; absent when there is none.
    #[cfg_attr(feature = "test-support", schema(format = Date, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_movement_date: Option<String>,
    /// As in `Summary`, for the range.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    older_card_payments: Option<OlderCardPayments>,
    /// As in `Summary`, for the range.
    accounts_behind: Vec<AccountBehind>,
    /// The months of the range that may lack the purchases of a card because
    /// its movements begin later: those before it and, when it begins on day 8
    /// or later, the one where it begins. With several cards with movements,
    /// only those with a payment of a card near them that has no other side.
    /// The oldest first; empty when an account is asked.
    #[cfg_attr(feature = "test-support", schema(max_items = 60))]
    months_before_card: Vec<Month>,
    /// The months of the range in which no checking account has a movement,
    /// between two that have: a statement may be missing. Only when the nearest
    /// month with movements on each side has 5 or more, all checking accounts
    /// together. The oldest first; empty when an account is asked.
    #[cfg_attr(feature = "test-support", schema(max_items = 60))]
    months_without_checking: Vec<Month>,
    /// Every month of the range, the oldest first, those without transactions
    /// at zero. Empty when there is no data and no range was asked.
    #[cfg_attr(feature = "test-support", schema(max_items = 60))]
    points: Vec<EvolutionPoint>,
}

/// The first three figures are those of the summary of the month.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct EvolutionPoint {
    month: Month,
    income_cents: i64,
    /// As a positive amount.
    spending_cents: i64,
    /// Income minus spending.
    balance_cents: i64,
    /// Of the category asked, positive in the sense of its kind; absent when
    /// none was asked.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_total_cents: Option<i64>,
    /// Against the point before; absent in the first one.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_change_cents: Option<i64>,
    /// The change in the size of the total before; absent when that is zero.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    category_change_basis_points: Option<i64>,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/transactions",
    operation_id = "listTransactions",
    tag = "reporting",
    summary = "The transactions that match, newest movement first unless another order is asked",
    params(TransactionQuery),
    responses(
        (status = 200, description = "A page of the transactions", body = TransactionPage),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_transactions(
    State(application): State<Application>,
    query: Result<Query<TransactionQuery>, QueryRejection>,
) -> Result<Json<TransactionPage>, ApiError> {
    let query = read_query(query)?;
    let page = page(query.limit, query.offset)?;
    let order = query.order.into();
    let filter = TransactionFilter::from(query);
    let found = application
        .run(move |application, unit| {
            ListTransactions {
                transactions: unit,
                current_owner: &application.current_owner,
            }
            .run(&filter, order, page)
        })
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(Json(found.into()))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/reports/summary",
    operation_id = "getSummary",
    tag = "reporting",
    summary = "The figures of a period; without one, of everything imported",
    params(SummaryQuery),
    responses(
        (status = 200, description = "The figures", body = Summary),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn get_summary(
    State(application): State<Application>,
    query: Result<Query<SummaryQuery>, QueryRejection>,
) -> Result<Json<Summary>, ApiError> {
    let query = read_query(query)?;
    let (from, to) = (query.from, query.to);
    let filter = SummaryFilter::from(query);
    let summary = application
        .run(move |application, unit| {
            GetSummary {
                transactions: unit,
                current_owner: &application.current_owner,
                card_payment_categories: &starting_data::card_payment_categories(unit),
            }
            .run(&filter)
        })
        .await?;
    Ok(Json(Summary::of(summary, from, to)))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/reports/months",
    operation_id = "listMonthsWithData",
    tag = "reporting",
    summary = "The months that have transactions, the newest first",
    params(MonthsQuery),
    responses(
        (status = 200, description = "The months", body = MonthsWithData),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_months_with_data(
    State(application): State<Application>,
    query: Result<Query<MonthsQuery>, QueryRejection>,
) -> Result<Json<MonthsWithData>, ApiError> {
    let account_id = read_query(query)?.account_id.map(|id| id.0);
    let months = application
        .run(move |application, unit| {
            ListMonthsWithData {
                transactions: unit,
                current_owner: &application.current_owner,
            }
            .run(account_id.as_deref())
        })
        .await?;
    Ok(Json(MonthsWithData {
        months: months.into_iter().map(Month).collect(),
    }))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/reports/evolution",
    operation_id = "getEvolution",
    tag = "reporting",
    summary = "The figures of each month of a range, and of one category; without a range, of the last twelve months with data",
    params(EvolutionQuery),
    responses(
        (status = 200, description = "One point for each month", body = Evolution),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn get_evolution(
    State(application): State<Application>,
    query: Result<Query<EvolutionQuery>, QueryRejection>,
) -> Result<Json<Evolution>, ApiError> {
    let query = read_query(query)?;
    let category_id = query.category_id.map(|id| id.0);
    let asked = category_id.clone();
    let filter = SummaryFilter {
        account_id: query.account_id.map(|id| id.0),
        from: query.from.map(|month| month.0),
        to: query.to.map(|month| month.0),
    };
    let evolution = application
        .run(move |application, unit| {
            GetEvolution {
                transactions: unit,
                current_owner: &application.current_owner,
                card_payment_categories: &starting_data::card_payment_categories(unit),
            }
            .run(&filter, asked.as_deref())
            .map_err(ApiError::from)
        })
        .await?;
    Ok(Json(Evolution::of(evolution, category_id)))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    get,
    path = "/reports/groups",
    operation_id = "listGroups",
    tag = "reporting",
    summary = "The places where money went, or came from, internal transfers apart: the largest total first. The list behind one has its group_id, the same direction, period and account, and counted_as=counted",
    params(GroupQuery),
    responses(
        (status = 200, description = "A page of the groups", body = GroupPage),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn list_groups(
    State(application): State<Application>,
    query: Result<Query<GroupQuery>, QueryRejection>,
) -> Result<Json<GroupPage>, ApiError> {
    let query = read_query(query)?;
    let page = page(query.limit, query.offset)?;
    let direction = query.direction.into();
    let filter = SummaryFilter {
        account_id: query.account_id.map(|id| id.0),
        from: query.from.map(|month| month.0),
        to: query.to.map(|month| month.0),
    };
    let found = application
        .run(move |application, unit| {
            ListGroups {
                transactions: unit,
                current_owner: &application.current_owner,
            }
            .run(&filter, direction, page)
        })
        .await?;
    Ok(Json(GroupPage {
        items: found.items.into_iter().map(Group::from).collect(),
        total_count: found.total_count,
    }))
}

impl From<EvolutionError> for ApiError {
    fn from(error: EvolutionError) -> Self {
        match error {
            EvolutionError::RangeInvalid | EvolutionError::CategoryNotFollowed => {
                ApiError::validation_failed()
            }
            EvolutionError::Store(failure) => failure.into(),
        }
    }
}

impl From<TransactionOrder> for reporting::TransactionOrder {
    fn from(order: TransactionOrder) -> Self {
        match order {
            TransactionOrder::Newest => reporting::TransactionOrder::Newest,
            TransactionOrder::MostRepeated => reporting::TransactionOrder::MostRepeated,
        }
    }
}

impl From<TransactionQuery> for TransactionFilter {
    fn from(query: TransactionQuery) -> Self {
        TransactionFilter {
            account_id: query.account_id.map(|id| id.0),
            from: query.from.map(|month| month.0),
            to: query.to.map(|month| month.0),
            category_id: query.category_id.map(|id| id.0),
            direction: query.direction.map(shared::Direction::from),
            fixed_commitment: query.fixed_commitment,
            counted_as: query.counted_as.map(|total| match total {
                CountedAs::Income => reporting::CountedAs::Income,
                CountedAs::Spending => reporting::CountedAs::Spending,
                CountedAs::Counted => reporting::CountedAs::Counted,
                CountedAs::InternalTransfer => reporting::CountedAs::InternalTransfer,
            }),
            group_id: query.group_id.map(|id| id.0),
        }
    }
}

impl From<SummaryQuery> for SummaryFilter {
    fn from(query: SummaryQuery) -> Self {
        SummaryFilter {
            account_id: query.account_id.map(|id| id.0),
            from: query.from.map(|month| month.0),
            to: query.to.map(|month| month.0),
        }
    }
}

impl From<reporting::TransactionPage> for TransactionPage {
    fn from(page: reporting::TransactionPage) -> Self {
        TransactionPage {
            items: page.items.into_iter().map(Transaction::from).collect(),
            total_count: page.total_count,
            sum_cents: page.sum.cents(),
        }
    }
}

impl From<reporting::CategorizedTransaction> for Transaction {
    fn from(transaction: reporting::CategorizedTransaction) -> Self {
        Transaction {
            id: transaction.id,
            account_id: transaction.account_id,
            account_name: transaction.account_name,
            import_id: transaction.import_id,
            movement_date: date_text(transaction.movement_date),
            description: transaction.description,
            amount_cents: transaction.amount.cents(),
            direction: transaction.amount.direction().into(),
            category_id: transaction.category_id,
            category_name: transaction.category_name,
            category_kind: transaction.category_kind.into(),
            source: match transaction.source {
                reporting::AssignmentSource::Manual => AssignmentSource::Manual,
                reporting::AssignmentSource::Rule => AssignmentSource::Rule,
                reporting::AssignmentSource::Default => AssignmentSource::Default,
            },
        }
    }
}

impl From<reporting::CategoryTotal> for CategoryTotal {
    fn from(line: reporting::CategoryTotal) -> Self {
        CategoryTotal {
            category_id: line.category_id,
            category_name: line.category_name,
            category_kind: line.kind.into(),
            total_cents: line.total.cents(),
            share_basis_points: line.share_basis_points,
            transaction_count: line.transaction_count,
            fixed_commitment: line.fixed_commitment,
        }
    }
}

impl From<reporting::MovementTotals> for MovementTotals {
    fn from(totals: reporting::MovementTotals) -> Self {
        MovementTotals {
            transaction_count: totals.transaction_count,
            in_cents: totals.money_in.cents(),
            out_cents: totals.money_out.cents(),
        }
    }
}

impl From<reporting::OlderCardPayments> for OlderCardPayments {
    fn from(older: reporting::OlderCardPayments) -> Self {
        let payments = OlderCardPayments {
            card_account_id: None,
            card_account_name: None,
            card_first_movement_date: None,
            transaction_count: older.transaction_count,
            total_cents: older.total.cents(),
        };
        match older.card {
            Some(card) => OlderCardPayments {
                card_account_id: Some(card.account_id),
                card_account_name: Some(card.account_name),
                card_first_movement_date: Some(date_text(card.first_movement_date)),
                ..payments
            },
            None => payments,
        }
    }
}

fn behind(accounts: Vec<reporting::AccountBehind>) -> Vec<AccountBehind> {
    accounts
        .into_iter()
        .map(|account| AccountBehind {
            account_id: account.account_id,
            account_name: account.account_name,
            account_type: account.account_type.into(),
            last_movement_date: date_text(account.last_movement_date),
            in_doubt_from: Month(account.in_doubt_from),
            unmatched_payment_date: account.unmatched_payment_date.map(date_text),
        })
        .collect()
}

impl Summary {
    fn of(summary: reporting::Summary, from: Option<Month>, to: Option<Month>) -> Self {
        let lines = |side: Vec<reporting::CategoryTotal>| {
            side.into_iter().map(CategoryTotal::from).collect()
        };
        Summary {
            from,
            to,
            first_movement_date: summary.first_movement_date.map(date_text),
            last_movement_date: summary.last_movement_date.map(date_text),
            income_cents: summary.income.cents(),
            spending_cents: summary.spending.cents(),
            balance_cents: summary.balance.cents(),
            income_by_category: lines(summary.income_by_category),
            spending_by_category: lines(summary.spending_by_category),
            fixed_commitments_cents: summary.fixed_commitments.cents(),
            other_spending_cents: summary.other_spending.cents(),
            fixed_commitments_share_of_income_basis_points: summary
                .fixed_commitments_share_of_income_basis_points,
            internal_transfers: summary.internal_transfers.into(),
            older_card_payments: summary.older_card_payments.map(OlderCardPayments::from),
            accounts_behind: behind(summary.accounts_behind),
            uncategorized: summary.uncategorized.into(),
            top_spending_groups: summary
                .top_spending_groups
                .into_iter()
                .map(Group::from)
                .collect(),
        }
    }
}

impl From<reporting::Group> for Group {
    fn from(group: reporting::Group) -> Self {
        let (category_id, category_name) = group.category.map(|one| (one.id, one.name)).unzip();
        Group {
            group_id: group.id,
            name: group.name,
            rule_text: group.rule_text,
            transaction_count: group.transaction_count,
            total_cents: group.total.cents(),
            average_cents: group.average.cents(),
            category_id,
            category_name,
        }
    }
}

impl Evolution {
    fn of(evolution: reporting::Evolution, category_id: Option<String>) -> Self {
        Evolution {
            category_id,
            first_movement_date: evolution.first_movement_date.map(date_text),
            last_movement_date: evolution.last_movement_date.map(date_text),
            older_card_payments: evolution.older_card_payments.map(OlderCardPayments::from),
            accounts_behind: behind(evolution.accounts_behind),
            months_before_card: evolution
                .months_before_card
                .into_iter()
                .map(Month)
                .collect(),
            months_without_checking: evolution
                .months_without_checking
                .into_iter()
                .map(Month)
                .collect(),
            points: evolution
                .points
                .into_iter()
                .map(EvolutionPoint::from)
                .collect(),
        }
    }
}

impl From<reporting::EvolutionPoint> for EvolutionPoint {
    fn from(point: reporting::EvolutionPoint) -> Self {
        EvolutionPoint {
            month: Month(point.month),
            income_cents: point.income.cents(),
            spending_cents: point.spending.cents(),
            balance_cents: point.balance.cents(),
            category_total_cents: point.category_total.map(shared::Money::cents),
            category_change_cents: point.category_change.map(shared::Money::cents),
            category_change_basis_points: point.category_change_basis_points,
        }
    }
}
