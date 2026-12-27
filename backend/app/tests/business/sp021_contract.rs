//! SP-021, "Contracts and data" (T-086): the contract of cycle 10. The route of
//! the groups with its parameters and its protection, and the new fields of the
//! reports and of the import. SP-009/TC-1, the part of the contract.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use axum_test::multipart::{MultipartForm, Part};
use bank_classifier::platform::contract;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, Importing};
use crate::sp003_upload::ROUTES;
use crate::sp004_contract::SUMMARY;
use crate::sp010_contract::NOBODY;
use crate::sp019_contract::EVOLUTION;

pub const GROUPS: &str = "/api/reports/groups";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

#[tokio::test]
async fn sp009_without_a_movement_there_is_no_group() {
    let running = Running::start();
    for query in [
        "direction=out".to_string(),
        "direction=in".into(),
        format!("direction=out&from=2025-12&to=2026-01&account_id={NOBODY}&limit=200&offset=9"),
    ] {
        let answer = running.get(&format!("{GROUPS}?{query}")).await;
        answer.assert_status_ok();
        assert_eq!(body(&answer), json!({ "items": [], "total_count": 0 }));
    }
}

#[tokio::test]
async fn sp009_a_parameter_with_a_value_that_is_not_accepted_is_refused() {
    let running = Running::start();
    for query in [
        // The direction is required.
        "",
        "from=2026-01",
        "direction=",
        "direction=Out",
        "direction=both",
        "direction=out&direction=in",
        "direction=out&from=2026",
        "direction=out&to=2026-13",
        "direction=out&account_id=conta",
        "direction=out&account_id=",
        "direction=out&limit=0",
        "direction=out&limit=201",
        "direction=out&limit=x",
        "direction=out&offset=-1",
        "direction=out&name=LOJA",
        "direction=out&group_id=00000000-0000-4000-8000-000000000009",
    ] {
        let refused = running.get(&format!("{GROUPS}?{query}")).await;
        assert_eq!(refused.status_code(), UNPROCESSABLE, "{query}");
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
}

#[tokio::test]
async fn sp009_the_groups_are_behind_the_protection() {
    let running = Running::start();
    let address = format!("{GROUPS}?direction=out");
    let refused = running.anonymous(Method::GET, &address).await;
    assert_problem(&refused, StatusCode::UNAUTHORIZED, "session_required");
    let foreign = running
        .with_token(Method::POST, GROUPS)
        .add_header(ORIGIN, "http://example.org")
        .await;
    assert_problem(&foreign, StatusCode::FORBIDDEN, "request_refused");
    let read = running
        .with_token(Method::GET, &address)
        .add_header(ORIGIN, "http://example.org")
        .await;
    assert!(read.maybe_header("access-control-allow-origin").is_none());
}

// SP-009/TC-1: only months, identifiers, fixed words and numbers.
#[test]
fn sp009_tc1_no_parameter_of_the_groups_is_free_text() {
    let parameters = contract::address_parameters();
    let of_groups: Vec<_> = parameters
        .iter()
        .filter(|(operation, ..)| operation == "listGroups")
        .map(|(_, name, _)| name.as_str())
        .collect();
    let expected = ["direction", "from", "to", "account_id", "limit", "offset"];
    assert_eq!(of_groups, expected);
    // `sp001_contract` checks that every one of them is bounded.
}

#[tokio::test]
async fn sp009_a_group_of_the_summary_has_its_rule_text_and_its_average() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("20-03-2026", "COMPRA 5521 LOJA AZUL", -100)
        .movement("19-03-2026", "COMPRA 1234 LOJA AZUL", -101);
    app.import_as_proposed(file.exported()).await;
    let summary = body(&app.running.get(SUMMARY).await);
    let group = &summary["top_spending_groups"][0];
    assert_eq!(group["name"], "COMPRA LOJA AZUL");
    assert_eq!(group["rule_text"], "LOJA AZUL");
    // Half a cent is rounded away from zero.
    assert_eq!(group["average_cents"], 101);
}

#[tokio::test]
async fn sp021_the_evolution_always_tells_the_months_without_the_checking_account() {
    let running = Running::start();
    for query in ["", "?from=2026-01&to=2026-03"] {
        let evolution = body(&running.get(&format!("{EVOLUTION}{query}")).await);
        assert_eq!(evolution["months_without_checking"], json!([]));
    }
}

fn upload(account: &str, file: Vec<u8>) -> MultipartForm {
    let part = Part::bytes(file).file_name("synthetic.csv");
    MultipartForm::new()
        .add_text("account_id", account)
        .add_part("file", part)
}

#[tokio::test]
async fn sp005_the_preview_tells_how_many_rows_can_be_read() {
    let app = Importing::start().await;
    let preview = |header: &'static str| {
        let file = Statement::checking()
            .with_header(header)
            .movement("20-03-2026", "LOJA", -100)
            .movement("19-03-2026", "LOJA", -200)
            .line("sem data;x;LOJA;-1.00;;");
        app.running
            .post_form(ROUTES[0], upload(&app.account, file.exported()))
    };
    let known = body(&preview("Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo").await);
    assert_eq!(known["interpreted_rows"].as_array().unwrap().len(), 3);
    assert_eq!(known["readable_row_count"], 2);
    // SP-005, Behavior 4: the header, and the row that is no movement.
    let lines: Vec<_> = known["header_candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["row_number"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [13, 16]);
}

#[tokio::test]
async fn sp005_a_header_row_that_is_not_a_candidate_is_refused() {
    let app = Importing::start().await;
    let file = Statement::checking().movement("20-03-2026", "LOJA", -100);
    let send = |row: &'static str| {
        let sent = upload(&app.account, file.exported()).add_text("header_row", row);
        app.running.post_form(ROUTES[0], sent)
    };
    for row in ["1", "4000000000"] {
        assert_problem(&send(row).await, UNPROCESSABLE, "mapping_invalid");
    }
    for row in ["", "0", "-1", "+1", "1.0", "x", "99999999999"] {
        assert_problem(&send(row).await, UNPROCESSABLE, "validation_failed");
    }
    let unreadable = upload(&app.account, b"x".to_vec()).add_text("header_row", "1");
    let refused = app.running.post_form(ROUTES[0], unreadable).await;
    assert_problem(&refused, UNPROCESSABLE, "file_not_readable");
}

#[tokio::test]
async fn sp005_the_mapping_has_the_two_columns_only_with_their_mode() {
    let app = Importing::start().await;
    let file = Statement::checking().movement("20-03-2026", "LOJA", -100);
    let separate = json!({
        "header_row": 13, "date_column": "Data lançamento", "description_column": "Descrição",
        "amount_mode": "debit_credit", "debit_column": "Débito", "credit_column": "Crédito",
        "positive_is_spending": false
    });
    let with = |name: &str, value: Value| {
        let mut changed = separate.clone();
        changed[name] = value;
        changed
    };
    let without = |name: &str| {
        let mut changed = separate.clone();
        changed.as_object_mut().unwrap().remove(name);
        changed
    };
    for route in ROUTES {
        for mapping in [
            with("credit_column", json!("Débito")),
            with("credit_column", json!("Descrição")),
            with("debit_column", Value::Null),
            with("amount_column", json!("Montante")),
            with("positive_is_spending", json!(true)),
            with("amount_mode", json!("signed")),
            without("debit_column"),
            without("credit_column"),
        ] {
            let sent = upload(&app.account, file.exported());
            let sent = sent.add_text("mapping", mapping.to_string());
            let refused = app.running.post_form(route, sent).await;
            assert_problem(&refused, UNPROCESSABLE, "mapping_invalid");
        }
    }
}
