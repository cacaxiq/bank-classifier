//! SP-020 and SP-008, "Contracts and data" (T-081): what the new operations
//! accept, that they are behind the request protection, and the new fields.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::body;
use crate::sp004_contract::SUMMARY;
use crate::sp006_contract::{RULES, RULE_PREVIEW};
use crate::sp010_contract::NOBODY;
use crate::sp019_contract::EVOLUTION;

pub const CATEGORIES: &str = "/api/categories";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

pub fn category_address(category: &str) -> String {
    format!("{CATEGORIES}/{category}")
}

#[tokio::test]
async fn sp020_without_a_movement_no_account_is_behind() {
    let running = Running::start();
    for route in [SUMMARY, EVOLUTION] {
        let answer = body(&running.get(route).await);
        assert_eq!(answer["accounts_behind"], json!([]), "{route}");
    }
}

#[tokio::test]
async fn sp008_a_category_with_a_value_that_is_not_accepted_is_refused() {
    let running = Running::start();
    let long = "ã".repeat(61);
    let refused_in_both = [
        json!({ "name": "", "kind": "income" }),
        json!({ "name": "  \u{200B} ", "kind": "income" }),
        json!({ "name": "\u{301}", "kind": "income" }),
        json!({ "name": long, "kind": "income" }),
        json!({ "name": 1, "kind": "income" }),
        json!({ "name": Value::Null, "kind": "income" }),
        json!({ "name": "Lazer", "kind": "uncategorized" }),
        json!({ "name": "Lazer", "kind": "Despesa" }),
        json!({ "name": "Lazer", "kind": Value::Null }),
        json!({ "name": "Lazer", "kind": "income", "fixed_commitment": true }),
        json!({ "name": "Lazer", "kind": "internal_transfer", "fixed_commitment": true }),
        json!({ "name": "Lazer", "kind": "spending", "fixed_commitment": 1 }),
        json!({ "name": "Lazer", "kind": "spending", "fixed_commitment": Value::Null }),
        json!([]),
        json!(["Lazer", "income"]),
        json!("x"),
    ];
    let before = body(&running.get(CATEGORIES).await);
    let address = category_address(before[0]["id"].as_str().unwrap());
    for input in &refused_in_both {
        for refused in [
            running.post(CATEGORIES, input).await,
            running.patch(&address, input).await,
        ] {
            assert_eq!(refused.status_code(), UNPROCESSABLE, "{input}");
            assert_problem(&refused, UNPROCESSABLE, "validation_failed");
        }
    }
    for incomplete in [
        json!({}),
        json!({ "name": "A" }),
        json!({ "kind": "income" }),
    ] {
        let refused = running.post(CATEGORIES, &incomplete).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
    assert_eq!(body(&running.get(CATEGORIES).await), before);
}

#[tokio::test]
async fn sp008_a_deletion_needs_one_category_to_move_to() {
    let running = Running::start();
    let address = category_address(NOBODY);
    for query in [
        String::new(),
        "?move_to=".into(),
        "?move_to=Compras".into(),
        format!("?move_to={NOBODY}&move_to={NOBODY}"),
        format!("?move_to={NOBODY}&name=Compras"),
        format!("?move_to={NOBODY}&rules="),
        format!("?move_to={NOBODY}&rules=keep"),
        format!("?move_to={NOBODY}&rules=move&rules=move"),
    ] {
        let refused = running.delete(&format!("{address}{query}")).await;
        assert_eq!(refused.status_code(), UNPROCESSABLE, "{query}");
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
}

#[tokio::test]
async fn sp008_a_category_that_nobody_has_is_not_found() {
    let running = Running::start();
    for id in [NOBODY, "Compras", "%FF"] {
        let address = category_address(id);
        let changed = running.patch(&address, &json!({ "name": "Lazer" })).await;
        assert_problem(&changed, StatusCode::NOT_FOUND, "not_found");
        for rules in ["", "&rules=move", "&rules=delete"] {
            let deletion = format!("{address}?move_to={NOBODY}{rules}");
            let deleted = running.delete(&deletion).await;
            assert_problem(&deleted, StatusCode::NOT_FOUND, "not_found");
        }
    }
}

#[tokio::test]
async fn sp008_the_three_operations_need_the_token_and_the_own_origin() {
    let running = Running::start();
    for (method, path) in [
        (Method::POST, CATEGORIES.to_string()),
        (Method::PATCH, category_address(NOBODY)),
        (Method::DELETE, category_address(NOBODY)),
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

#[tokio::test]
async fn sp008_what_leaves_a_rule_is_told_only_for_a_rule_that_exists() {
    let running = Running::start();
    let rules = body(&running.get(RULES).await);
    let rule = &rules["items"][0]["id"];
    let mut input = json!({ "text": "LOJA", "direction": "both" });
    let of_a_new_rule = body(&running.post(RULE_PREVIEW, &input).await);
    assert!(of_a_new_rule.get("released_count").is_none());
    input["rule_id"] = rule.clone();
    let of_a_change = body(&running.post(RULE_PREVIEW, &input).await);
    assert_eq!(of_a_change["released_count"], 0);
    // Nothing was set by hand.
    let address = format!("{RULES}/{}", rule.as_str().unwrap());
    let changed = running.patch(&address, &json!({ "text": "LOJA" })).await;
    let deleted = running.delete(&address).await;
    for answer in [changed, deleted] {
        answer.assert_status_ok();
        assert!(body(&answer).get("left_by_hand").is_none());
    }
}
