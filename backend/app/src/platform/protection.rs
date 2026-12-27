//! Request protection (ADR 0007, ADR 0010). The checks run before any
//! handler, in this order: `Host`, `Origin`, start-up token, body.

use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::rejection::{BytesRejection, FailedToBufferBody};
use axum::extract::{DefaultBodyLimit, FromRequest, Request, State};
use axum::http::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, HOST, ORIGIN};
use axum::http::{HeaderMap, HeaderName, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;

use super::http::{problem, ProblemCode};
use super::logging::Cause;
use super::token::StartupToken;

/// Every route accepts at most 16 kB, and only JSON, except the two that
/// receive a statement file.
pub const BODY_LIMIT_BYTES: usize = 16 * 1024;

const HEALTH_PATH: &str = "/api/health";
const UPLOAD_PATHS: [&str; 2] = ["/api/imports", "/api/imports/preview"];

/// What a request is checked against.
pub struct Guard {
    port: u16,
    token: StartupToken,
    /// For the requests that carry a statement file.
    upload_limit_bytes: usize,
}

impl Guard {
    pub fn new(port: u16, token: StartupToken, upload_limit_bytes: usize) -> Self {
        Guard {
            port,
            token,
            upload_limit_bytes,
        }
    }
}

pub async fn protect(State(guard): State<Arc<Guard>>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    let method = request.method();
    let path = request.uri().path();

    if !host_allowed(single(headers, &HOST), guard.port) {
        return refused(Cause::HostNotAllowed);
    }
    if changes_data(method) && !origin_allowed(single(headers, &ORIGIN), guard.port) {
        return refused(Cause::OriginNotAllowed);
    }
    if needs_token(method, path) && !bearer_matches(single(headers, &AUTHORIZATION), &guard.token) {
        return problem(
            StatusCode::UNAUTHORIZED,
            ProblemCode::SessionRequired,
            Cause::SessionRequired,
        );
    }

    if receives_file(method, path) {
        return pass_upload(request, guard.upload_limit_bytes, next).await;
    }

    let (parts, body) = request.into_parts();
    let declared_too_large = single(&parts.headers, &CONTENT_LENGTH)
        .and_then(|length| length.parse::<u64>().ok())
        .is_some_and(|length| length > BODY_LIMIT_BYTES as u64);
    if declared_too_large {
        return too_large();
    }
    let bytes = match read_limited(body).await {
        Ok(bytes) => bytes,
        Err(BytesRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_))) => {
            return too_large();
        }
        // The client went away, or what it sent is not a valid body.
        Err(_) => {
            return problem(
                StatusCode::BAD_REQUEST,
                ProblemCode::ValidationFailed,
                Cause::BodyUnreadable,
            );
        }
    };
    if !bytes.is_empty()
        && !is_media_type("application/json", single(&parts.headers, &CONTENT_TYPE))
    {
        return problem(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ProblemCode::ValidationFailed,
            Cause::ContentTypeNotJson,
        );
    }

    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}

/// The body is not read here: the handler measures it while it receives the
/// parts, and reading stops at the limit set on the request.
async fn pass_upload(mut request: Request, limit_bytes: usize, next: Next) -> Response {
    if !is_media_type(
        "multipart/form-data",
        single(request.headers(), &CONTENT_TYPE),
    ) {
        return problem(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ProblemCode::ValidationFailed,
            Cause::ContentTypeNotMultipart,
        );
    }
    DefaultBodyLimit::max(limit_bytes).apply(&mut request);
    next.run(request).await
}

/// Reading stops at the limit, whatever the request declared.
async fn read_limited(body: Body) -> Result<Bytes, BytesRejection> {
    let mut request = Request::new(body);
    DefaultBodyLimit::max(BODY_LIMIT_BYTES).apply(&mut request);
    Bytes::from_request(request, &()).await
}

fn refused(cause: Cause) -> Response {
    problem(StatusCode::FORBIDDEN, ProblemCode::RequestRefused, cause)
}

fn too_large() -> Response {
    problem(
        StatusCode::PAYLOAD_TOO_LARGE,
        ProblemCode::ValidationFailed,
        Cause::BodyTooLarge,
    )
}

/// The value of a header that is present exactly once and is plain text.
fn single<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let first = values.next()?;
    if values.next().is_some() {
        return None;
    }
    first.to_str().ok()
}

/// Stops DNS rebinding: the browser must have asked for the loopback address
/// by one of its two names, on this port.
pub fn host_allowed(host: Option<&str>, port: u16) -> bool {
    host.is_some_and(|host| {
        host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")
    })
}

/// A changing request must come from the product's own interface; a missing
/// `Origin` is refused.
pub fn origin_allowed(origin: Option<&str>, port: u16) -> bool {
    origin.is_some_and(|origin| {
        origin == format!("http://127.0.0.1:{port}") || origin == format!("http://localhost:{port}")
    })
}

fn changes_data(method: &Method) -> bool {
    method != Method::GET && method != Method::HEAD
}

pub fn is_api_path(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

/// Everything under `/api` except reading the health endpoint.
fn needs_token(method: &Method, path: &str) -> bool {
    is_api_path(path) && !(path == HEALTH_PATH && !changes_data(method))
}

fn receives_file(method: &Method, path: &str) -> bool {
    method == Method::POST && UPLOAD_PATHS.contains(&path)
}

fn bearer_matches(authorization: Option<&str>, token: &StartupToken) -> bool {
    const SCHEME: &str = "bearer ";
    authorization.is_some_and(|value| {
        value
            .get(..SCHEME.len())
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case(SCHEME))
            && token.matches(&value[SCHEME.len()..])
    })
}

fn is_media_type(expected: &str, content_type: Option<&str>) -> bool {
    content_type.is_some_and(|value| {
        value
            .split(';')
            .next()
            .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(expected))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn host_must_be_the_loopback_address_on_this_port() {
        assert!(host_allowed(Some("127.0.0.1:8765"), 8765));
        assert!(host_allowed(Some("localhost:8765"), 8765));
        for host in [
            "127.0.0.1",
            "localhost",
            "127.0.0.1:9999",
            "example.org:8765",
            "127.0.0.1:8765.example.org",
            "LOCALHOST:8765",
            "[::1]:8765",
            "",
        ] {
            assert!(!host_allowed(Some(host), 8765), "{host:?}");
        }
        assert!(!host_allowed(None, 8765));
    }

    #[test]
    fn origin_must_be_the_products_own() {
        assert!(origin_allowed(Some("http://127.0.0.1:8765"), 8765));
        assert!(origin_allowed(Some("http://localhost:8765"), 8765));
        for origin in [
            "https://127.0.0.1:8765",
            "http://127.0.0.1:9999",
            "http://example.org",
            "http://127.0.0.1:8765/",
            "null",
            "",
        ] {
            assert!(!origin_allowed(Some(origin), 8765), "{origin:?}");
        }
        assert!(!origin_allowed(None, 8765));
    }

    #[test]
    fn only_reading_health_needs_no_token() {
        assert!(!needs_token(&Method::GET, "/api/health"));
        assert!(!needs_token(&Method::HEAD, "/api/health"));
        assert!(needs_token(&Method::POST, "/api/health"));
        assert!(needs_token(&Method::GET, "/api/session"));
        assert!(needs_token(&Method::GET, "/api"));
        assert!(needs_token(&Method::GET, "/api/health/"));
        assert!(needs_token(&Method::GET, "/api/anything/else"));
        assert!(!needs_token(&Method::GET, "/"));
        assert!(!needs_token(&Method::GET, "/apiary"));
    }

    #[test]
    fn only_the_two_upload_routes_receive_a_file() {
        assert!(receives_file(&Method::POST, "/api/imports"));
        assert!(receives_file(&Method::POST, "/api/imports/preview"));
        assert!(!receives_file(&Method::PUT, "/api/imports"));
        assert!(!receives_file(&Method::GET, "/api/imports"));
        assert!(!receives_file(&Method::POST, "/api/imports/"));
        assert!(!receives_file(&Method::POST, "/api/accounts"));
    }

    #[test]
    fn bearer_token_must_equal_the_startup_token() {
        let token = StartupToken::generate();
        let value = token.expose();
        assert!(bearer_matches(Some(&format!("Bearer {value}")), &token));
        assert!(bearer_matches(Some(&format!("bearer {value}")), &token));
        assert!(!bearer_matches(Some(value), &token));
        assert!(!bearer_matches(Some(&format!("Basic {value}")), &token));
        assert!(!bearer_matches(Some(&format!("Bearer  {value}")), &token));
        assert!(!bearer_matches(Some(&format!("Bearer {value}x")), &token));
        assert!(!bearer_matches(Some("Bearer "), &token));
        assert!(!bearer_matches(Some("Bé"), &token));
        assert!(!bearer_matches(None, &token));
    }

    #[test]
    fn only_json_is_a_json_content_type() {
        let is_json = |value| is_media_type("application/json", value);
        assert!(is_json(Some("application/json")));
        assert!(is_json(Some("Application/JSON; charset=utf-8")));
        assert!(!is_json(Some("text/plain")));
        assert!(!is_json(Some("application/json-patch+json")));
        assert!(!is_json(Some("")));
        assert!(!is_json(None));
    }

    #[test]
    fn a_repeated_header_is_not_trusted() {
        let mut headers = HeaderMap::new();
        assert_eq!(single(&headers, &HOST), None);
        headers.append(HOST, HeaderValue::from_static("127.0.0.1:8765"));
        assert_eq!(single(&headers, &HOST), Some("127.0.0.1:8765"));
        headers.append(HOST, HeaderValue::from_static("example.org"));
        assert_eq!(single(&headers, &HOST), None);
    }
}
