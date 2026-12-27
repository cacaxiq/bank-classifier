//! SP-006, "Contracts and data" (T-052): the bodies of the three routes are
//! checked, the routes are behind the request protection, and TC-2.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::SUMMARY;
use crate::sp004_figures::{write, Movement};

pub const RULES: &str = "/api/rules";
pub const RULE_PREVIEW: &str = "/api/rules/preview";
const SOME_ID: &str = "00000000-0000-4000-8000-000000000009";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

pub fn category_of(transaction: &str) -> String {
    format!("/api/transactions/{transaction}/category")
}

#[tokio::test]
async fn sp006_a_body_with_a_value_that_is_not_accepted_gives_its_code() {
    let running = Running::start();
    let long = "a".repeat(101);
    let texts = [
        (json!(""), "rule_text_too_short"),
        (json!("ab"), "rule_text_too_short"),
        (json!("  a  "), "rule_text_too_short"),
        (json!("ab\u{301}"), "rule_text_too_short"),
        (json!(long), "validation_failed"),
        (json!("LO\u{0}JA"), "validation_failed"),
        (json!("..."), "validation_failed"),
        (json!("´^~"), "validation_failed"),
        (json!(123), "validation_failed"),
        (Value::Null, "validation_failed"),
    ];
    let rule = |text: &Value, direction: &str| json!({ "text": text, "direction": direction, "category_id": SOME_ID });
    for route in [RULES, RULE_PREVIEW] {
        for (text, code) in &texts {
            let refused = running.post(route, &rule(text, "both")).await;
            assert_problem(&refused, UNPROCESSABLE, code);
        }
        for direction in ["", "In", "ambas"] {
            let refused = running.post(route, &rule(&json!("LOJA"), direction)).await;
            assert_problem(&refused, UNPROCESSABLE, "validation_failed");
        }
        for incomplete in [
            json!({}),
            json!([]),
            json!({ "text": "LOJA", "category_id": SOME_ID }),
            json!({ "direction": "in", "category_id": SOME_ID }),
        ] {
            let refused = running.post(route, &incomplete).await;
            assert_problem(&refused, UNPROCESSABLE, "validation_failed");
        }
    }
    let without_category = json!({ "text": "LOJA", "direction": "in" });
    let refused = running.post(RULES, &without_category).await;
    assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    for wrong in [json!({}), json!({ "category_id": 1 }), json!("x")] {
        let refused = running.put(&category_of(SOME_ID), &wrong).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
}

#[tokio::test]
async fn sp006_the_three_routes_need_the_token_and_the_own_origin() {
    let running = Running::start();
    let correction = category_of(SOME_ID);
    for (method, path) in [
        (Method::PUT, correction.as_str()),
        (Method::POST, RULES),
        (Method::POST, RULE_PREVIEW),
    ] {
        let without_token = running
            .anonymous(method.clone(), path)
            .add_header(ORIGIN, running.origin())
            .await;
        assert_problem(&without_token, StatusCode::UNAUTHORIZED, "session_required");
        let elsewhere = running
            .with_token(method, path)
            .add_header(ORIGIN, "http://example.org")
            .await;
        assert_problem(&elsewhere, StatusCode::FORBIDDEN, "request_refused");
    }
}

async fn summary(app: &Importing, scope: &str) -> Value {
    let answer = app.running.get(&format!("{SUMMARY}?{scope}")).await;
    answer.assert_status_ok();
    body(&answer)
}

fn dates(summary: &Value) -> [Option<&str>; 2] {
    ["first_movement_date", "last_movement_date"].map(|name| summary.get(name)?.as_str())
}

// SP-006/TC-2
#[tokio::test]
async fn sp006_tc2_the_summary_has_the_dates_of_what_is_in_scope() {
    let app = Importing::start().await;
    let empty = summary(&app, "").await;
    let names = empty.as_object().unwrap();
    assert!(!names.contains_key("first_movement_date"));
    assert!(!names.contains_key("last_movement_date"));

    let other = new_account(&app.running, "Outra").await;
    let movement = |date, category| Movement {
        date,
        cents: -100,
        category,
    };
    let transfer = "Pagamento do cartão de crédito";
    let here = [
        movement("2026-02-10", "Compras"),
        movement("2026-01-31", transfer),
        movement("2026-03-02", "Por categorizar"),
    ];
    write(&mut app.store(), &app.account, &here);
    let there = [
        movement("2025-12-31", "Compras"),
        movement("2026-04-01", transfer),
    ];
    write(&mut app.store(), &other, &there);

    let account = format!("account_id={}", app.account);
    for (scope, expected) in [
        ("", Some(["2025-12-31", "2026-04-01"])),
        (&account, Some(["2026-01-31", "2026-03-02"])),
        (
            "from=2026-01&to=2026-02",
            Some(["2026-01-31", "2026-02-10"]),
        ),
        ("from=2026-04", Some(["2026-04-01"; 2])),
        ("from=2027-01", None),
        (&format!("{account}&to=2025-12"), None),
    ] {
        let expected = expected.map_or([None; 2], |dates| dates.map(Some));
        assert_eq!(dates(&summary(&app, scope).await), expected, "{scope}");
    }
}

// SP-006/TC-2
#[tokio::test]
async fn sp006_tc2_each_line_has_the_kind_of_its_category_whatever_its_name() {
    let app = Importing::start().await;
    let movement = |cents, category| Movement {
        date: "2026-03-05",
        cents,
        category,
    };
    let movements = [
        movement(500, "Salário"),
        movement(100, "Por categorizar"),
        movement(-300, "Compras"),
        movement(-200, "Por categorizar"),
    ];
    write(&mut app.store(), &app.account, &movements);
    app.store()
        .execute_batch(
            "UPDATE categories SET name = 'A rever', normalized_name = 'a rever'
             WHERE kind = 'uncategorized'",
        )
        .unwrap();
    let summary = summary(&app, "").await;
    let lines = |side: &str| -> Vec<(String, String)> {
        let text = |line: &Value, name: &str| line[name].as_str().unwrap().to_string();
        let lines = summary[side].as_array().unwrap().iter();
        lines
            .map(|line| (text(line, "category_name"), text(line, "category_kind")))
            .collect()
    };
    let line = |name: &str, kind: &str| (name.to_string(), kind.to_string());
    assert_eq!(
        lines("income_by_category"),
        [line("Salário", "income"), line("A rever", "uncategorized")]
    );
    assert_eq!(
        lines("spending_by_category"),
        [
            line("Compras", "spending"),
            line("A rever", "uncategorized")
        ]
    );
}
