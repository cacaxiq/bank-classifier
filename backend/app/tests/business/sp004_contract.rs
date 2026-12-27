//! SP-004, "Contracts and data" (T-047): the parameters of the two read routes
//! and the confirmation part of the import are checked, and both routes are
//! behind the start-up token.

use axum::http::{Method, StatusCode};
use axum_test::multipart::{MultipartForm, Part};
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_upload::{new_account, ROUTES};

pub const TRANSACTIONS: &str = "/api/transactions";
pub const SUMMARY: &str = "/api/reports/summary";
const SOME_ID: &str = "00000000-0000-4000-8000-000000000009";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

#[tokio::test]
async fn sp004_without_a_movement_the_list_is_empty_and_the_figures_are_zero() {
    let running = Running::start();
    let read = |text: String| -> Value { serde_json::from_str(&text).unwrap() };
    let page = read(running.get(TRANSACTIONS).await.text());
    assert_eq!(
        page,
        json!({ "items": [], "total_count": 0, "sum_cents": 0 })
    );
    let nothing = json!({ "transaction_count": 0, "in_cents": 0, "out_cents": 0 });
    let summary = read(
        running
            .get(&format!("{SUMMARY}?from=2026-01&to=2026-03"))
            .await
            .text(),
    );
    assert_eq!(
        summary,
        json!({
            "from": "2026-01",
            "to": "2026-03",
            "income_cents": 0,
            "spending_cents": 0,
            "balance_cents": 0,
            "income_by_category": [],
            "spending_by_category": [],
            "fixed_commitments_cents": 0,
            "other_spending_cents": 0,
            "internal_transfers": nothing,
            "accounts_behind": [],
            "uncategorized": nothing,
            "top_spending_groups": []
        })
    );
}

#[tokio::test]
async fn sp004_a_parameter_with_a_value_that_is_not_accepted_is_refused() {
    let running = Running::start();
    let for_both = [
        "account_id=",
        "account_id=conta",
        "from=",
        "from=2026",
        "from=2026-13",
        "to=2026-3",
        "to=2026-03-01",
        "from=2026-01&from=2026-02",
        "unknown=1",
    ];
    let for_the_list = [
        "category_id=Supermercado",
        "direction=both",
        "direction=",
        "fixed_commitment=1",
        "fixed_commitment=yes",
        "counted_as=uncategorized",
        "limit=0",
        "limit=201",
        "limit=-1",
        "limit=ten",
        "offset=-1",
        "offset=4294967296",
    ];
    let refused = for_both
        .iter()
        .flat_map(|query| [(TRANSACTIONS, *query), (SUMMARY, *query)])
        .chain(for_the_list.map(|query| (TRANSACTIONS, query)))
        // The summary has no such parameter.
        .chain([(SUMMARY, "limit=50"), (SUMMARY, "direction=in")])
        .chain([(SUMMARY, "group_id=00000000-0000-4000-8000-000000000009")]);
    for (route, query) in refused {
        let answer = running.get(&format!("{route}?{query}")).await;
        assert_eq!(answer.status_code(), UNPROCESSABLE, "{route}?{query}");
        assert_problem(&answer, UNPROCESSABLE, "validation_failed");
    }
}

#[tokio::test]
async fn sp004_every_value_of_the_contract_is_accepted() {
    let running = Running::start();
    for query in [
        &format!("account_id={SOME_ID}&category_id={SOME_ID}"),
        "from=2025-12&to=2026-01",
        "direction=in",
        "direction=out",
        "fixed_commitment=true",
        "fixed_commitment=false",
        "counted_as=income",
        "counted_as=spending",
        "counted_as=counted",
        "counted_as=internal_transfer",
        "limit=1",
        "limit=200&offset=1000",
    ] {
        let answer = running.get(&format!("{TRANSACTIONS}?{query}")).await;
        assert_eq!(answer.status_code(), StatusCode::OK, "{query}");
    }
    let summary = format!("{SUMMARY}?account_id={SOME_ID}&from=2026-01&to=2026-01");
    running.get(&summary).await.assert_status_ok();
}

#[tokio::test]
async fn sp004_both_read_routes_need_the_token() {
    let running = Running::start();
    for route in [TRANSACTIONS, SUMMARY] {
        let refused = running.anonymous(Method::GET, route).await;
        assert_problem(&refused, StatusCode::UNAUTHORIZED, "session_required");
    }
}

// SP-004, Behavior 9: only `true` and `false`.
#[tokio::test]
async fn sp004_the_confirmation_is_true_or_false() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let form = |confirmed: &str| {
        MultipartForm::new()
            .add_text("account_id", &account)
            .add_part("file", Part::bytes(b"x".to_vec()).file_name("a.csv"))
            .add_text("money_in_confirmed", confirmed)
    };
    for route in ROUTES {
        for wrong in ["", "1", "yes", "True", "true ", "falsehood", "null"] {
            let refused = running.post_form(route, form(wrong)).await;
            assert_problem(&refused, UNPROCESSABLE, "validation_failed");
        }
        let twice = form("true").add_text("money_in_confirmed", "true");
        let refused = running.post_form(route, twice).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
    for right in ["true", "false"] {
        let answer = running.post_form(ROUTES[0], form(right)).await;
        assert_problem(&answer, UNPROCESSABLE, "file_not_readable");
    }
}
