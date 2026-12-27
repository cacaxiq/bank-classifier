//! SP-019, "Contracts and data" (T-073): the parameters of the routes of the
//! reports are checked, and the routes are behind the request protection.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::body;
use crate::sp004_contract::TRANSACTIONS;
use crate::sp010_contract::NOBODY;

pub const MONTHS: &str = "/api/reports/months";
pub const EVOLUTION: &str = "/api/reports/evolution";

#[tokio::test]
async fn sp019_without_a_movement_the_reports_are_empty() {
    let running = Running::start();
    for (route, expected) in [
        (MONTHS, json!({ "months": [] })),
        (
            EVOLUTION,
            json!({
                "accounts_behind": [], "months_before_card": [],
                "months_without_checking": [], "points": []
            }),
        ),
    ] {
        let answer = running.get(route).await;
        answer.assert_status_ok();
        assert_eq!(body(&answer), expected, "{route}");
    }
}

#[tokio::test]
async fn sp019_a_parameter_with_a_value_that_is_not_accepted_is_refused() {
    let running = Running::start();
    let for_both = ["account_id=", "account_id=conta", "limit=1", "unknown=1"];
    let for_the_evolution = [
        "from=",
        "from=2026",
        "from=2026-13",
        "to=2026-3",
        "to=2026-03-01",
        "from=2026-01&from=2026-02",
        "category_id=",
        "category_id=Supermercado",
        "group_id=00000000-0000-4000-8000-000000000009",
    ];
    let for_the_list = ["group_id=", "group_id=LOJA", "group_id=1"];
    let refused = for_both
        .iter()
        .flat_map(|query| [(MONTHS, *query), (EVOLUTION, *query)])
        .chain(for_the_evolution.map(|query| (EVOLUTION, query)))
        .chain(for_the_list.map(|query| (TRANSACTIONS, query)))
        // The months have no range.
        .chain([(MONTHS, "from=2026-01")]);
    for (route, query) in refused {
        let answer = running.get(&format!("{route}?{query}")).await;
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_eq!(answer.status_code(), status, "{route}?{query}");
        assert_problem(&answer, status, "validation_failed");
    }
}

#[tokio::test]
async fn sp019_every_parameter_of_the_contract_is_accepted() {
    let running = Running::start();
    for address in [
        format!("{MONTHS}?account_id={NOBODY}"),
        format!("{EVOLUTION}?from=2025-12&to=2026-01&account_id={NOBODY}"),
    ] {
        running.get(&address).await.assert_status_ok();
    }
}

#[tokio::test]
async fn sp019_a_group_that_nobody_has_is_not_found() {
    let running = Running::start();
    let address = format!("{TRANSACTIONS}?group_id={NOBODY}");
    let refused = running.get(&address).await;
    assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
}

#[tokio::test]
async fn sp019_the_reports_are_behind_the_protection() {
    let running = Running::start();
    for route in [MONTHS, EVOLUTION] {
        let refused = running.anonymous(Method::GET, route).await;
        assert_problem(&refused, StatusCode::UNAUTHORIZED, "session_required");
        // Nothing changes there, and nobody else's page may try.
        let foreign = running
            .with_token(Method::POST, route)
            .add_header(ORIGIN, "http://example.org")
            .await;
        assert_problem(&foreign, StatusCode::FORBIDDEN, "request_refused");
        // Another page cannot read an answer that no header gives it.
        let read = running
            .with_token(Method::GET, route)
            .add_header(ORIGIN, "http://example.org")
            .await;
        assert!(read.maybe_header("access-control-allow-origin").is_none());
    }
}
