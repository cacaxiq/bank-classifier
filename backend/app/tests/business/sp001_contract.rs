//! SP-001/TC-10: the running API and `contracts/openapi.yaml` agree.

use std::path::PathBuf;

use axum::http::StatusCode;
use bank_classifier::platform::contract;

use crate::sp001_protection::{assert_problem, Running};

fn contract_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/openapi.yaml")
}

// SP-001/TC-10
#[test]
fn sp001_tc10_generated_document_equals_the_contract_file() {
    let kept = std::fs::read_to_string(contract_file()).expect("contracts/openapi.yaml");
    assert_eq!(
        contract::openapi_yaml(),
        kept,
        "contracts/openapi.yaml differs from the code"
    );
}

/// Writes the contract file from the code. Run by hand after an agreed change:
/// `cargo test --manifest-path backend/Cargo.toml --test business -- --ignored write_the_contract_file`
#[test]
#[ignore = "changes contracts/openapi.yaml; run by hand"]
fn write_the_contract_file() {
    std::fs::write(contract_file(), contract::openapi_yaml()).unwrap();
}

// SP-001/TC-10: the document would be worth little if a documented path did not exist.
#[tokio::test]
async fn sp001_tc10_every_documented_path_is_served() {
    let app = Running::start();
    let paths = contract::documented_paths();
    assert_eq!(
        paths,
        [
            "/api/accounts",
            "/api/accounts/{accountId}",
            "/api/categories",
            "/api/categories/{categoryId}",
            "/api/data/deletion",
            "/api/health",
            "/api/imports",
            "/api/imports/preview",
            "/api/imports/{importId}",
            "/api/reports/evolution",
            "/api/reports/groups",
            "/api/reports/months",
            "/api/reports/summary",
            "/api/rules",
            "/api/rules/preview",
            "/api/rules/{ruleId}",
            "/api/session",
            "/api/settings/storage",
            "/api/transactions",
            "/api/transactions/{transactionId}/category"
        ]
    );
    for path in paths {
        if path.ends_with("{importId}") || path.ends_with("{accountId}") {
            // An unknown one is like an unknown path: see `sp016_imports` and
            // `sp014_deletion`.
            continue;
        }
        if path == "/api/data/deletion" {
            let refused = app.post(&path, &serde_json::json!({})).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        if path.ends_with("{ruleId}") || path.ends_with("{categoryId}") {
            let refused = app.patch(&path, &serde_json::json!([])).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        if path.starts_with("/api/imports") {
            // Served, and only for a form with a file.
            let refused = app.post(&path, &serde_json::json!({})).await;
            let status = StatusCode::UNSUPPORTED_MEDIA_TYPE;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        if path.starts_with("/api/rules") {
            let refused = app.post(&path, &serde_json::json!({})).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        if path.ends_with("/category") {
            let refused = app.put(&path, &serde_json::json!({})).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        if path == "/api/reports/groups" {
            // Money in or money out: never both.
            let refused = app.get(&path).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            continue;
        }
        let response = app.get(&path).await;
        assert!(response.status_code().is_success(), "{path}");
    }
}

// SP-001/TC-10
#[tokio::test]
async fn sp001_tc10_no_documentation_is_served() {
    let app = Running::start();
    for path in [
        "/api",
        "/api/",
        "/api/openapi.json",
        "/api/openapi.yaml",
        "/api/docs",
        "/api/swagger-ui",
        "/api/redoc",
    ] {
        let response = app.get(path).await;
        assert_eq!(response.status_code(), StatusCode::NOT_FOUND, "{path}");
    }
    // Outside `/api` every unknown address is the interface.
    let interface = app.get("/").await.text();
    for path in ["/openapi.json", "/openapi.yaml", "/docs", "/swagger-ui"] {
        assert_eq!(app.get(path).await.text(), interface, "{path}");
    }
}

// Architecture 3.1, F4: no free text travels in an address.
#[test]
fn sp004_no_parameter_of_an_address_is_free_text() {
    let parameters = contract::address_parameters();
    assert_eq!(parameters.len(), 39);
    for (operation, name, schema) in parameters {
        let is_bounded = match schema["type"].as_str() {
            Some("string") => ["enum", "pattern", "format"]
                .iter()
                .any(|limit| !schema[limit].is_null()),
            Some("integer" | "boolean") => true,
            _ => false,
        };
        assert!(is_bounded, "{operation}: {name} is {schema}");
    }
}
