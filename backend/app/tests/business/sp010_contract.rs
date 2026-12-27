//! SP-010 and SP-016, "Contracts and data" (T-058, T-059): the bodies and the
//! parameters of the new operations are checked, and their routes are behind
//! the request protection.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::IMPORT;
use crate::sp004_contract::TRANSACTIONS;
use crate::sp006_contract::{RULES, RULE_PREVIEW};

pub const NOBODY: &str = "00000000-0000-4000-8000-000000000009";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

pub fn rule_address(rule: &str) -> String {
    format!("{RULES}/{rule}")
}

pub fn import_address(import: &str) -> String {
    format!("{IMPORT}/{import}")
}

#[tokio::test]
async fn sp010_a_change_with_a_value_that_is_not_accepted_gives_its_code() {
    let running = Running::start();
    let address = rule_address(NOBODY);
    for (change, code) in [
        (json!({ "text": "" }), "rule_text_too_short"),
        (json!({ "text": "ab" }), "rule_text_too_short"),
        (json!({ "text": "a".repeat(101) }), "validation_failed"),
        (json!({ "text": "LO\u{0}JA" }), "validation_failed"),
        (json!({ "text": "..." }), "validation_failed"),
        (json!({ "text": 123 }), "validation_failed"),
        (json!({ "text": Value::Null }), "validation_failed"),
        (json!({ "direction": "ambas" }), "validation_failed"),
        (json!({ "direction": Value::Null }), "validation_failed"),
        (json!({ "category_id": 1 }), "validation_failed"),
        (json!({ "category_id": Value::Null }), "validation_failed"),
        (json!([]), "validation_failed"),
        (json!(["LOJA"]), "validation_failed"),
        (json!("x"), "validation_failed"),
    ] {
        let refused = running.patch(&address, &change).await;
        assert_problem(&refused, UNPROCESSABLE, code);
    }
    for rule in [json!(1), Value::Null] {
        let input = json!({ "text": "LOJA", "direction": "in", "rule_id": rule });
        let refused = running.post(RULE_PREVIEW, &input).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
}

#[tokio::test]
async fn sp010_sp016_a_parameter_with_a_value_that_is_not_accepted_is_refused() {
    let running = Running::start();
    let of_a_page = [
        "limit=0",
        "limit=201",
        "limit=-1",
        "limit=ten",
        "offset=-1",
        "offset=4294967296",
        "limit=1&limit=2",
        "unknown=1",
        // No text travels in an address.
        "q=LOJA",
    ];
    let refused = of_a_page
        .iter()
        .flat_map(|query| [(RULES, *query), (IMPORT, *query)])
        .chain([
            (RULES, "category_id="),
            (RULES, "category_id=Compras"),
            (TRANSACTIONS, "order="),
            (TRANSACTIONS, "order=oldest"),
            (TRANSACTIONS, "order=newest&order=newest"),
        ]);
    for (route, query) in refused {
        let answer = running.get(&format!("{route}?{query}")).await;
        assert_eq!(answer.status_code(), UNPROCESSABLE, "{route}?{query}");
        assert_problem(&answer, UNPROCESSABLE, "validation_failed");
    }
    for (route, query) in [
        (RULES, format!("category_id={NOBODY}&limit=200&offset=9")),
        (IMPORT, "limit=1&offset=1000".into()),
        (TRANSACTIONS, "order=newest".into()),
        (TRANSACTIONS, "order=most_repeated&direction=in".into()),
    ] {
        let answer = running.get(&format!("{route}?{query}")).await;
        assert_eq!(answer.status_code(), StatusCode::OK, "{route}?{query}");
    }
}

#[tokio::test]
async fn sp010_sp016_the_new_routes_need_the_token_and_the_own_origin() {
    let running = Running::start();
    for route in [RULES, IMPORT] {
        let refused = running.anonymous(Method::GET, route).await;
        assert_problem(&refused, StatusCode::UNAUTHORIZED, "session_required");
    }
    for (method, path) in [
        (Method::PATCH, rule_address(NOBODY)),
        (Method::DELETE, rule_address(NOBODY)),
        (Method::DELETE, import_address(NOBODY)),
    ] {
        let without_token = running
            .anonymous(method.clone(), &path)
            .add_header(ORIGIN, running.origin())
            .await;
        assert_problem(&without_token, StatusCode::UNAUTHORIZED, "session_required");
        let elsewhere = running
            .with_token(method.clone(), &path)
            .add_header(ORIGIN, "http://example.org")
            .await;
        assert_problem(&elsewhere, StatusCode::FORBIDDEN, "request_refused");
        let nowhere = running.with_token(method, &path).await;
        assert_problem(&nowhere, StatusCode::FORBIDDEN, "request_refused");
    }
}
