//! SP-001/TC-3, TC-4 and TC-5: who may talk to the API, and what every
//! response carries.

use std::path::Path;

use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, HOST, ORIGIN};
use axum::http::{Method, StatusCode};
use axum_test::multipart::MultipartForm;
use axum_test::{TestRequest, TestResponse, TestServer};
use bank_classifier::platform::settings::StatementLimits;
use bank_classifier::testing::{start_in, start_with_limits, TestApp};
use serde_json::Value;
use tempfile::TempDir;

use crate::process::data_folder;

/// The application on a temporary folder, reached through the HTTP adapter.
pub struct Running {
    pub app: TestApp,
    server: TestServer,
    _folder: TempDir,
}

impl Running {
    pub fn start() -> Self {
        Self::on(data_folder(), start_in)
    }

    /// With other limits for the statement files.
    pub fn start_with_limits(limits: StatementLimits) -> Self {
        Self::on(data_folder(), |folder| start_with_limits(folder, limits))
    }

    fn on(folder: TempDir, start: impl FnOnce(&Path) -> TestApp) -> Self {
        let app = start(folder.path());
        let server = TestServer::new(app.router.clone());
        Running {
            app,
            server,
            _folder: folder,
        }
    }

    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.app.port)
    }

    /// A request as the browser of the person sends it, without the token.
    pub fn anonymous(&self, method: Method, path: &str) -> TestRequest {
        self.server
            .method(method, path)
            .add_header(HOST, format!("127.0.0.1:{}", self.app.port))
    }

    pub fn with_token(&self, method: Method, path: &str) -> TestRequest {
        self.anonymous(method, path)
            .add_header(AUTHORIZATION, format!("Bearer {}", self.app.token))
    }

    pub async fn get(&self, path: &str) -> TestResponse {
        self.with_token(Method::GET, path).await
    }

    /// Sends JSON as the interface does.
    pub async fn post(&self, path: &str, body: &Value) -> TestResponse {
        self.with_token(Method::POST, path)
            .add_header(ORIGIN, self.origin())
            .json(body)
            .await
    }

    /// Sends a changed value as the interface does.
    pub async fn put(&self, path: &str, body: &Value) -> TestResponse {
        self.with_token(Method::PUT, path)
            .add_header(ORIGIN, self.origin())
            .json(body)
            .await
    }

    /// Sends the values to change as the interface does.
    pub async fn patch(&self, path: &str, body: &Value) -> TestResponse {
        self.with_token(Method::PATCH, path)
            .add_header(ORIGIN, self.origin())
            .json(body)
            .await
    }

    pub async fn delete(&self, path: &str) -> TestResponse {
        self.with_token(Method::DELETE, path)
            .add_header(ORIGIN, self.origin())
            .await
    }

    /// Sends a form as the interface does.
    pub async fn post_form(&self, path: &str, form: MultipartForm) -> TestResponse {
        self.with_token(Method::POST, path)
            .add_header(ORIGIN, self.origin())
            .multipart(form)
            .await
    }
}

pub fn assert_problem(response: &TestResponse, status: StatusCode, code: &str) {
    assert_eq!(response.status_code(), status);
    assert_eq!(response.header(CONTENT_TYPE), "application/problem+json");
    let body: Value = serde_json::from_str(&response.text()).unwrap();
    assert_eq!(body["code"], code);
    assert_eq!(body["status"], status.as_u16());
    assert_eq!(body.as_object().unwrap().len(), 4, "nothing else is told");
}

// SP-001/TC-3
#[tokio::test]
async fn sp001_tc3_a_foreign_host_is_refused_everywhere() {
    let running = Running::start();
    let port = running.app.port;
    for host in [
        "example.org".to_string(),
        format!("example.org:{port}"),
        "127.0.0.1".to_string(),
        format!("127.0.0.1:{}", port ^ 1),
    ] {
        for path in ["/", "/api/health", "/api/session"] {
            let response = running
                .server
                .get(path)
                .add_header(HOST, host.clone())
                .add_header(AUTHORIZATION, format!("Bearer {}", running.app.token))
                .await;
            assert_problem(&response, StatusCode::FORBIDDEN, "request_refused");
        }
    }
    let by_name = running
        .server
        .get("/api/health")
        .add_header(HOST, format!("localhost:{port}"))
        .await;
    by_name.assert_status_ok();
}

// SP-001/TC-3
#[tokio::test]
async fn sp001_tc3_a_changing_request_with_a_foreign_or_missing_origin_is_refused() {
    let running = Running::start();
    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        let missing = running.with_token(method.clone(), "/api/session").await;
        assert_problem(&missing, StatusCode::FORBIDDEN, "request_refused");
        for origin in ["http://example.org", "null", "http://127.0.0.1:1"] {
            let foreign = running
                .with_token(method.clone(), "/api/session")
                .add_header(ORIGIN, origin)
                .await;
            assert_problem(&foreign, StatusCode::FORBIDDEN, "request_refused");
        }
        let own = running
            .with_token(method, "/api/session")
            .add_header(ORIGIN, running.origin())
            .await;
        assert_problem(&own, StatusCode::NOT_FOUND, "not_found");
    }
}

// SP-001/TC-3: the checks run in the stated order.
#[tokio::test]
async fn sp001_tc3_origin_is_judged_before_the_token_and_the_token_before_the_body() {
    let running = Running::start();
    let no_origin_no_token = running.anonymous(Method::POST, "/api/session").await;
    assert_problem(
        &no_origin_no_token,
        StatusCode::FORBIDDEN,
        "request_refused",
    );
    let no_token_large_body = running
        .anonymous(Method::POST, "/api/session")
        .add_header(ORIGIN, running.origin())
        .text("x".repeat(20_000))
        .await;
    assert_problem(
        &no_token_large_body,
        StatusCode::UNAUTHORIZED,
        "session_required",
    );
}

// SP-001/TC-4
#[tokio::test]
async fn sp001_tc4_the_session_needs_the_startup_token() {
    let running = Running::start();
    let written = std::fs::read_to_string(running.app.data_dir.join("session.token")).unwrap();
    assert_eq!(written, running.app.token);

    let without = running.anonymous(Method::GET, "/api/session").await;
    assert_problem(&without, StatusCode::UNAUTHORIZED, "session_required");

    let wrong = running
        .anonymous(Method::GET, "/api/session")
        .add_header(AUTHORIZATION, format!("Bearer {}", "0".repeat(64)))
        .await;
    assert_problem(&wrong, StatusCode::UNAUTHORIZED, "session_required");

    for name in ["token", "access_token"] {
        let in_query = running
            .anonymous(Method::GET, "/api/session")
            .add_query_param(name, &running.app.token)
            .await;
        assert_problem(&in_query, StatusCode::UNAUTHORIZED, "session_required");
    }

    let valid = running
        .anonymous(Method::GET, "/api/session")
        .add_header(AUTHORIZATION, format!("Bearer {written}"))
        .await;
    valid.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(valid.text(), "");
}

// SP-001/TC-4
#[tokio::test]
async fn sp001_tc4_health_answers_without_a_token_and_says_nothing_else() {
    let running = Running::start();
    let response = running.anonymous(Method::GET, "/api/health").await;
    response.assert_status_ok();
    assert_eq!(response.text(), r#"{"status":"ok"}"#);
}

// SP-001/TC-4
#[tokio::test]
async fn sp001_tc4_an_unknown_api_path_tells_nothing_without_the_token() {
    let running = Running::start();
    let without = running.anonymous(Method::GET, "/api/unknown").await;
    assert_problem(&without, StatusCode::UNAUTHORIZED, "session_required");
    let with = running.get("/api/unknown").await;
    assert_problem(&with, StatusCode::NOT_FOUND, "not_found");
}

// SP-001, Behavior 4
#[tokio::test]
async fn sp001_a_body_must_be_small_and_json() {
    let running = Running::start();
    let post = || {
        running
            .with_token(Method::POST, "/api/session")
            .add_header(ORIGIN, running.origin())
    };
    let too_large = post().json(&"x".repeat(16 * 1024)).await;
    assert_problem(
        &too_large,
        StatusCode::PAYLOAD_TOO_LARGE,
        "validation_failed",
    );
    let not_json = post().text("name=value").await;
    assert_problem(
        &not_json,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "validation_failed",
    );
    // At the limit (two quotes included) the body passes; the route has no POST.
    let at_limit = post().json(&"x".repeat(16 * 1024 - 2)).await;
    assert_problem(&at_limit, StatusCode::NOT_FOUND, "not_found");
}

// SP-001/TC-5
#[tokio::test]
async fn sp001_tc5_every_response_carries_the_protection_headers() {
    let running = Running::start();
    let responses = [
        ("interface", running.get("/").await),
        ("screen address", running.get("/ecra/qualquer").await),
        ("health", running.get("/api/health").await),
        ("session", running.get("/api/session").await),
        ("not found", running.get("/api/unknown").await),
        (
            "no token",
            running.anonymous(Method::GET, "/api/session").await,
        ),
        (
            "refused",
            running.with_token(Method::POST, "/api/session").await,
        ),
        (
            "too large",
            running
                .with_token(Method::POST, "/api/session")
                .add_header(ORIGIN, running.origin())
                .text("x".repeat(20_000))
                .await,
        ),
    ];
    for (name, response) in responses {
        let header = |key: &str| {
            let value = response.maybe_header(key);
            value.map(|value| value.to_str().unwrap().to_string())
        };
        let expected = [
            ("x-content-type-options", "nosniff"),
            ("cross-origin-resource-policy", "same-origin"),
            ("referrer-policy", "no-referrer"),
            ("x-frame-options", "DENY"),
            (
                "content-security-policy",
                "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
                 font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
            ),
        ];
        for (key, value) in expected {
            assert_eq!(header(key).as_deref(), Some(value), "{name}: {key}");
        }
        if !["interface", "screen address"].contains(&name) {
            assert_eq!(
                header("cache-control").as_deref(),
                Some("no-store"),
                "{name}"
            );
        }
        let cross_origin = response
            .headers()
            .keys()
            .any(|key| key.as_str().starts_with("access-control-"));
        assert!(!cross_origin, "{name}");
    }
}

// SP-001, Behavior 4: screen addresses work, and only by reading.
#[tokio::test]
async fn sp001_any_other_path_serves_the_interface() {
    let running = Running::start();
    let index = running.anonymous(Method::GET, "/").await;
    index.assert_status_ok();
    assert_eq!(index.header(CONTENT_TYPE), "text/html; charset=utf-8");
    assert!(index.text().contains(r#"<html lang="pt-PT">"#));
    let screen = running.anonymous(Method::GET, "/movimentos/lista").await;
    screen.assert_status_ok();
    assert_eq!(screen.text(), index.text());
    let changing = running
        .anonymous(Method::POST, "/")
        .add_header(ORIGIN, running.origin())
        .await;
    assert_problem(&changing, StatusCode::NOT_FOUND, "not_found");
}
