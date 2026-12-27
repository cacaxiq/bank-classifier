//! SP-003, Behavior 1: receiving a statement file. S-001/AC-8 (size) and
//! SP-003/TC-6 (API side).

use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, ORIGIN};
use axum::http::{Method, StatusCode};
use axum_test::multipart::{MultipartForm, Part};
use axum_test::TestResponse;
use bank_classifier::platform::settings::StatementLimits;
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};

pub const ROUTES: [&str; 2] = ["/api/imports/preview", "/api/imports"];

/// Creates a checking account and returns its id.
pub async fn new_account(running: &Running, name: &str) -> String {
    new_account_of(running, name, "checking").await
}

/// Creates an account of a type and returns its id.
pub async fn new_account_of(running: &Running, name: &str, account_type: &str) -> String {
    let input = json!({ "name": name, "type": account_type });
    let created = running.post("/api/accounts", &input).await;
    created.assert_status(StatusCode::CREATED);
    let account: Value = serde_json::from_str(&created.text()).unwrap();
    account["id"].as_str().unwrap().to_string()
}

fn file(content: impl Into<Vec<u8>>) -> Part {
    Part::bytes(content.into()).file_name("synthetic.csv")
}

fn form(account: &str, content: impl Into<Vec<u8>>) -> MultipartForm {
    MultipartForm::new()
        .add_text("account_id", account)
        .add_part("file", file(content))
}

fn mapping() -> Value {
    json!({
        "header_row": 1,
        "date_column": "Data",
        "description_column": "Descrição",
        "amount_mode": "signed",
        "amount_column": "Montante",
        "positive_is_spending": false
    })
}

fn assert_refused(response: &TestResponse, code: &str) {
    assert_problem(response, StatusCode::UNPROCESSABLE_ENTITY, code);
}

fn assert_too_large(response: &TestResponse) {
    assert_problem(response, StatusCode::PAYLOAD_TOO_LARGE, "file_too_large");
}

#[tokio::test]
async fn sp003_missing_repeated_and_too_many_parts_are_refused() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    for route in ROUTES {
        let forms = [
            MultipartForm::new().add_text("account_id", &account),
            MultipartForm::new().add_part("file", file("x")),
            form(&account, "x").add_text("account_id", &account),
            form(&account, "x").add_part("file", file("x")),
            form(&account, "x")
                .add_text("mapping", "")
                .add_text("mapping", ""),
            form(&account, "x")
                .add_text("a", "")
                .add_text("b", "")
                .add_text("c", "")
                .add_text("d", ""),
        ];
        for one in forms {
            let refused = running.post_form(route, one).await;
            assert_refused(&refused, "validation_failed");
        }
    }
}

#[tokio::test]
async fn sp003_a_part_with_another_name_is_ignored() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let with_others = form(&account, "x")
        .add_text("other", "text")
        .add_text("more", "text");
    let answer = running.post_form("/api/imports/preview", with_others).await;
    assert_refused(&answer, "file_not_readable");
}

#[tokio::test]
async fn sp003_a_body_that_is_not_the_form_it_says_is_refused() {
    let running = Running::start();
    for route in ROUTES {
        for (content_type, status) in [
            ("multipart/form-data; boundary=edge", 422),
            ("multipart/form-data", 422),
            ("application/json", 415),
            ("text/csv", 415),
        ] {
            let answer = running
                .with_token(Method::POST, route)
                .add_header(ORIGIN, running.origin())
                .bytes("--edge\r\nnonsense".into())
                .add_header(CONTENT_TYPE, content_type)
                .await;
            let status = StatusCode::from_u16(status).unwrap();
            assert_problem(&answer, status, "validation_failed");
        }
    }
}

#[tokio::test]
async fn sp003_an_unknown_account_is_not_found_and_judged_before_the_mapping() {
    let running = Running::start();
    for route in ROUTES {
        for account in ["", "unknown", "00000000-0000-4000-8000-000000000009"] {
            let sent = form(account, "x").add_text("mapping", "not json");
            let answer = running.post_form(route, sent).await;
            assert_problem(&answer, StatusCode::NOT_FOUND, "not_found");
        }
    }
}

#[tokio::test]
async fn sp003_an_account_of_somebody_else_is_not_found() {
    let running = Running::start();
    rusqlite::Connection::open(running.app.data_dir.join("bank-classifier.sqlite"))
        .unwrap()
        .execute(
            "INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now')",
            [],
        )
        .unwrap();
    for route in ROUTES {
        let answer = running.post_form(route, form("a2", "x")).await;
        assert_problem(&answer, StatusCode::NOT_FOUND, "not_found");
    }
}

#[tokio::test]
async fn sp003_a_mapping_that_is_not_valid_is_refused_before_the_file_is_read() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let with = |key: &str, value: Value| {
        let mut changed = mapping();
        changed[key] = value;
        changed.to_string()
    };
    let without_amount = {
        let mut changed = mapping();
        changed.as_object_mut().unwrap().remove("amount_column");
        changed.to_string()
    };
    let too_long = format!("{}{}", mapping(), " ".repeat(4096));
    for route in ROUTES {
        for text in [
            "not json",
            "[]",
            "{}",
            &with("amount_mode", json!("debit_credit")),
            &with("positive_is_spending", json!(1)),
            &with("header_row", json!(-1)),
            &with("header_row", json!("1")),
            &with("date_column", json!("Montante")),
            &with("description_column", json!("Data")),
            &with("amount_column", Value::Null),
            &with("debit_column", json!("Débito")),
            &without_amount,
            &too_long,
        ] {
            let sent = form(&account, "").add_text("mapping", text);
            let answer = running.post_form(route, sent).await;
            assert_refused(&answer, "mapping_invalid");
        }
        let text = mapping().to_string();
        let at_the_limit = format!("{text}{}", " ".repeat(4096 - text.len()));
        let sent = form(&account, "x").add_text("mapping", at_the_limit);
        let answer = running.post_form(route, sent).await;
        assert_refused(&answer, "file_not_readable");
    }
}

#[tokio::test]
async fn sp003_an_empty_mapping_counts_as_absent() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let sent = || form(&account, "x").add_text("mapping", "");
    let preview = running.post_form("/api/imports/preview", sent()).await;
    assert_refused(&preview, "file_not_readable");
    let import = running.post_form("/api/imports", sent()).await;
    assert_refused(&import, "mapping_required");
}

// S-001/AC-8 (size); SP-003/TC-6 (API)
#[tokio::test]
async fn sp003_tc6_a_file_or_a_request_over_the_limit_is_refused_first() {
    let running = Running::start_with_limits(StatementLimits {
        file_bytes: 1000,
        ..StatementLimits::default()
    });
    let account = new_account(&running, "Conta").await;
    for route in ROUTES {
        // The size comes before the parts, the account and the mapping.
        let file_over = MultipartForm::new()
            .add_text("mapping", "not json")
            .add_part("file", file("x".repeat(1001)));
        assert_too_large(&running.post_form(route, file_over).await);
        let repeated = form("unknown", "x")
            .add_text("account_id", "unknown")
            .add_part("file", file("x".repeat(1001)));
        assert_too_large(&running.post_form(route, repeated).await);
        let request_over = form(&account, "x").add_text("other", "x".repeat(64 * 1024 + 1000));
        assert_too_large(&running.post_form(route, request_over).await);

        let at_the_limit = form(&account, "x".repeat(1000)).add_text("other", "x".repeat(60_000));
        let answer = running.post_form(route, at_the_limit).await;
        assert_eq!(answer.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        running.get("/api/health").await.assert_status_ok();
    }
}

// SP-003/TC-6 (API), with the limit of the product.
#[tokio::test]
async fn sp003_tc6_ten_megabytes_are_the_limit() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let send = |size: usize| {
        let sent = form(&account, vec![b'x'; size]);
        running.post_form("/api/imports/preview", sent)
    };
    assert_too_large(&send(10_485_761).await);
    let at_the_limit = send(10_485_760).await;
    assert_ne!(
        at_the_limit.status_code(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
    running.get("/api/health").await.assert_status_ok();
}

// SP-003/TC-6 (API): over the wire, without sending what was declared.
#[cfg(unix)]
#[test]
fn sp003_tc6_a_declared_size_over_the_limit_is_refused_without_reading() {
    use crate::process::{data_folder, logged, RunningProcess};

    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let (port, token) = (process.port, process.token());
    for route in ROUTES {
        let answer = process.send(&format!(
            "POST {route} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: multipart/form-data; boundary=edge\r\nContent-Length: 20000000"
        ));
        assert!(answer.starts_with("HTTP/1.1 413 "));
        assert!(answer.contains("file_too_large"));
    }
    assert_eq!(process.session_status().as_deref(), Some("204"));
    let output = process.stop("INT");
    let refused = logged(&output.stdout)
        .into_iter()
        .filter(|line| line["event"] == "request" && line["status"] == 413)
        .inspect(|line| assert_eq!(line["cause"], "file_too_large"))
        .count();
    assert_eq!(refused, 2);
}

// SP-001/TC-3 and TC-4 on the two routes that are exempt from the body rules.
#[tokio::test]
async fn sp003_the_origin_and_the_token_are_checked_on_both_routes() {
    let running = Running::start();
    for route in ROUTES {
        let no_origin = running
            .with_token(Method::POST, route)
            .multipart(form("a", "x"))
            .await;
        assert_problem(&no_origin, StatusCode::FORBIDDEN, "request_refused");
        let foreign = running
            .with_token(Method::POST, route)
            .add_header(ORIGIN, "http://example.org")
            .multipart(form("a", "x"))
            .await;
        assert_problem(&foreign, StatusCode::FORBIDDEN, "request_refused");
        let no_token = running
            .anonymous(Method::POST, route)
            .add_header(ORIGIN, running.origin())
            .multipart(form("a", "x"))
            .await;
        assert_problem(&no_token, StatusCode::UNAUTHORIZED, "session_required");
        let wrong_token = running
            .anonymous(Method::POST, route)
            .add_header(ORIGIN, running.origin())
            .add_header(AUTHORIZATION, "Bearer wrong")
            .multipart(form("a", "x"))
            .await;
        assert_problem(&wrong_token, StatusCode::UNAUTHORIZED, "session_required");
    }
}

// SP-001, Behavior 4 stays as it was everywhere else.
#[tokio::test]
async fn sp003_the_other_routes_still_accept_only_small_json() {
    let running = Running::start();
    let form_elsewhere = running.post_form("/api/accounts", form("a", "x")).await;
    assert_problem(
        &form_elsewhere,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "validation_failed",
    );
    let large_elsewhere = running
        .post_form("/api/accounts", form("a", "x".repeat(20_000)))
        .await;
    assert_problem(
        &large_elsewhere,
        StatusCode::PAYLOAD_TOO_LARGE,
        "validation_failed",
    );
}
