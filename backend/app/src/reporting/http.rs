//! `/transactions` and `/reports`: what was imported, with its category, and
//! the figures calculated from it.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use bank_classifier_core::reporting::{
    self, GetSummary, ListTransactions, SummaryFilter, TransactionFilter,
};
use bank_classifier_core::shared::{self, MonthUnreadable};
use serde::{Deserialize, Serialize};

use crate::categorization::http::CategoryKind;
use crate::categorization::starting_data::card_payment_category;
use crate::importing::imports_http::Direction;
use crate::platform::application::{date_text, Application};
use crate::platform::http::{default_limit, page, read_query, ApiError, Id};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/transactions", get(list_transactions))
        .route("/api/reports/summary", get(get_summary))
}

/// A calendar month, `YYYY-MM`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[cfg_attr(
    feature = "test-support",
    derive(utoipa::ToSchema),
    schema(value_type = String, pattern = r"^\d{4}-(0[1-9]|1[0-2])$")
)]
#[serde(try_from = "String", into = "String")]
pub struct Month(shared::Month);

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

/// Payments of the card, made from checking accounts, that are older than the
/// first movement of the card and have no other side on it: the purchases they
/// paid were never imported.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct OlderCardPayments {
    card_account_id: String,
    card_account_name: String,
    /// Of the first movement of the card, whatever the period asked.
    #[cfg_attr(feature = "test-support", schema(format = Date))]
    card_first_movement_date: String,
    /// Of the period and the account asked; of the card, when that is the
    /// account.
    transaction_count: u32,
    /// As a positive amount.
    total_cents: i64,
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
    /// Only when there are any, and there is exactly one credit card account.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    older_card_payments: Option<OlderCardPayments>,
    uncategorized: MovementTotals,
    /// Always empty until the groups exist (SP-009).
    #[cfg_attr(feature = "test-support", schema(value_type = Vec<Object>, max_items = 0))]
    top_spending_groups: [(); 0],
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
        .await?;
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
                card_payment_category: &card_payment_category(),
            }
            .run(&filter)
        })
        .await?;
    Ok(Json(Summary::of(summary, from, to)))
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
        OlderCardPayments {
            card_account_id: older.card_account_id,
            card_account_name: older.card_account_name,
            card_first_movement_date: date_text(older.card_first_movement_date),
            transaction_count: older.transaction_count,
            total_cents: older.total.cents(),
        }
    }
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
            uncategorized: summary.uncategorized.into(),
            top_spending_groups: [],
        }
    }
}
