//! SP-014, "Contracts and data" (T-035): what the three operations accept, and
//! that they are behind the request protection.

use axum::http::header::ORIGIN;
use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::body;
use crate::sp003_upload::new_account;
use crate::sp010_contract::NOBODY;

pub const ACCOUNTS: &str = "/api/accounts";
pub const DELETION: &str = "/api/data/deletion";
pub const STORAGE: &str = "/api/settings/storage";

pub fn account_address(account: &str) -> String {
    format!("{ACCOUNTS}/{account}")
}

// S-008/AC-4 (API side): only a request that says so, and nothing else in it.
#[tokio::test]
async fn sp014_everything_is_deleted_only_when_it_is_confirmed() {
    let running = Running::start();
    new_account(&running, "Conta").await;
    for input in [
        json!({}),
        json!({ "confirmed": false }),
        json!({ "confirmed": Value::Null }),
        json!({ "confirmed": 1 }),
        json!({ "confirmed": "true" }),
        json!({ "confirmed": [true] }),
        json!({ "confirmed": true, "account_id": NOBODY }),
        json!({ "Confirmed": true }),
        json!([true]),
        json!(true),
        Value::Null,
    ] {
        let refused = running.post(DELETION, &input).await;
        assert_eq!(
            refused.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{input}"
        );
        assert_problem(
            &refused,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
        );
    }
    for text in [
        "",
        "{\"confirmed\":true",
        "{\"confirmed\":false,\"confirmed\":true}",
    ] {
        let refused = running
            .with_token(Method::POST, DELETION)
            .add_header(ORIGIN, running.origin())
            .text(text)
            .content_type("application/json")
            .await;
        assert_eq!(
            refused.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{text}"
        );
    }
    // A form of another page cannot say it either.
    let as_a_form = running
        .with_token(Method::POST, DELETION)
        .add_header(ORIGIN, running.origin())
        .text("{\"confirmed\":true}")
        .await;
    assert!(as_a_form.status_code().is_client_error());
    // In an address it says nothing.
    let in_the_address = running
        .post(&format!("{DELETION}?confirmed=true"), &json!({}))
        .await;
    assert_problem(
        &in_the_address,
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation_failed",
    );
    let accounts = body(&running.get(ACCOUNTS).await);
    assert_eq!(
        accounts.as_array().unwrap().len(),
        1,
        "something was deleted"
    );
}

#[tokio::test]
async fn sp014_the_three_operations_need_the_token_and_the_own_origin() {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let refused = running.anonymous(Method::GET, STORAGE).await;
    assert_problem(&refused, StatusCode::UNAUTHORIZED, "session_required");
    for (method, path) in [
        (Method::DELETE, account_address(&account)),
        (Method::POST, DELETION.to_string()),
    ] {
        let confirmed = json!({ "confirmed": true });
        let without_token = running
            .anonymous(method.clone(), &path)
            .add_header(ORIGIN, running.origin())
            .json(&confirmed)
            .await;
        assert_problem(&without_token, StatusCode::UNAUTHORIZED, "session_required");
        let elsewhere = running
            .with_token(method.clone(), &path)
            .add_header(ORIGIN, "http://example.org")
            .json(&confirmed)
            .await;
        assert_problem(&elsewhere, StatusCode::FORBIDDEN, "request_refused");
        let nowhere = running.with_token(method, &path).json(&confirmed).await;
        assert_problem(&nowhere, StatusCode::FORBIDDEN, "request_refused");
    }
    // Neither has another way in.
    for path in [DELETION.to_string(), account_address(&account)] {
        let refused = running.get(&path).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }
    let accounts = body(&running.get(ACCOUNTS).await);
    assert_eq!(
        accounts.as_array().unwrap().len(),
        1,
        "something was deleted"
    );
}
