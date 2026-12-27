//! SP-001/TC-6: nothing but event names, numbers and codes is ever written.
#![cfg(unix)]

use std::process::{Command, Output, Stdio};

use axum::routing::get;
use bank_classifier::platform::logging::install_panic_hook;
use bank_classifier::testing::{free_port, start_in};
use serde_json::Value;

use crate::process::RunningProcess;

const PANIC_CHILD: &str = "BANK_CLASSIFIER_TEST_PANIC_CHILD";

/// Everything written, as JSON lines; fails when a line is anything else.
fn lines(output: &[u8]) -> Vec<Value> {
    String::from_utf8(output.to_vec())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("only JSON lines"))
        .collect()
}

fn assert_absent(output: &Output, secrets: &[&str]) {
    for stream in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(stream);
        for secret in secrets {
            assert!(!text.contains(secret), "{secret:?} was written");
        }
    }
}

// SP-001/TC-6
#[test]
fn sp001_tc6_refused_and_unknown_requests_leave_only_codes() {
    let folder = tempfile::tempdir().unwrap();
    let port = free_port();
    let running = RunningProcess::start(folder.path(), port);
    let token = std::fs::read_to_string(folder.path().join("session.token")).unwrap();
    let host = format!("Host: 127.0.0.1:{port}");
    let bearer = format!("Authorization: Bearer {token}");

    let answers = [
        running.send("GET /raw-path-a HTTP/1.1\r\nHost: foreign-host.example"),
        running.send(&format!("POST /api/raw-path-b HTTP/1.1\r\n{host}")),
        running.send(&format!(
            "GET /api/session?token={token} HTTP/1.1\r\n{host}"
        )),
        running.send(&format!(
            "GET /api/raw-path-c?raw-query=1 HTTP/1.1\r\n{host}\r\n{bearer}"
        )),
        running.send(&format!("GET /raw-path-d?raw-query=2 HTTP/1.1\r\n{host}")),
        running.send(&format!("GET /api/session HTTP/1.1\r\n{host}\r\n{bearer}")),
        running.send("raw-garbage"),
    ];
    let statuses: Vec<&str> = answers.iter().map(|answer| &answer[9..12]).collect();
    assert_eq!(
        statuses,
        ["403", "403", "401", "404", "200", "204", "400"],
        "the requests did what the test means"
    );

    let output = running.stop("INT");
    assert!(output.stderr.is_empty());
    assert_absent(
        &output,
        &[&token, "raw-path", "raw-query", "raw-garbage", "foreign"],
    );
    // The folder given in the settings is not written either.
    assert_absent(&output, &[folder.path().to_str().unwrap()]);

    let lines = lines(&output.stdout);
    assert_eq!(lines[0]["event"], "app_started");
    assert_eq!(lines[0]["port"], port);
    assert_eq!(lines[0].as_object().unwrap().len(), 2);
    let requests: Vec<_> = lines
        .iter()
        .filter(|line| line["event"] == "request")
        .map(|line| {
            assert!(line["duration_ms"].is_u64());
            (
                line["method"].as_str().unwrap(),
                line["route"].as_str().unwrap(),
                line["status"].as_u64().unwrap(),
                line["cause"].as_str(),
            )
        })
        .collect();
    assert_eq!(
        requests,
        [
            ("GET", "unmatched", 403, Some("host_not_allowed")),
            ("POST", "unmatched", 403, Some("origin_not_allowed")),
            ("GET", "unmatched", 401, Some("session_required")),
            ("GET", "unmatched", 404, Some("not_found")),
            ("GET", "interface", 200, None),
            ("GET", "/api/session", 204, None),
        ]
    );
    assert_eq!(lines.last().unwrap()["event"], "app_stopped");
}

/// Not a test by itself: the process the next test starts. It serves the
/// application with one extra route whose handler panics with the token and
/// "file content" in the message.
#[tokio::test]
async fn panic_child() {
    if std::env::var_os(PANIC_CHILD).is_none() {
        return;
    }
    install_panic_hook();
    let folder = tempfile::tempdir().unwrap();
    let port = free_port();
    let app = start_in(folder.path(), port);
    let token = app.token.clone();
    let router = app.router.route(
        "/provoked-panic",
        get(move || async move {
            if !token.is_empty() {
                panic!("secret-content {token}");
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let ask = move |path: &'static str| {
        tokio::task::spawn_blocking(move || {
            use std::io::{Read, Write};
            let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                stream,
                "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut answer = String::new();
            let _ = stream.read_to_string(&mut answer);
            answer
        })
    };
    assert_eq!(ask("/provoked-panic").await.unwrap(), "");
    // The panic is contained: the process still answers.
    assert!(ask("/api/health").await.unwrap().contains(" 200 "));
    server.abort();
}

// SP-001/TC-6
#[test]
fn sp001_tc6_a_provoked_panic_leaves_only_file_and_line() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["sp001_logging::panic_child", "--exact", "--nocapture"])
        .env(PANIC_CHILD, "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_absent(
        &output,
        &["secret-content", "provoked-panic", "panicked at"],
    );

    let text = String::from_utf8(output.stdout).unwrap();
    // The test runner prints its own lines around the ones of the product.
    let logged: Vec<Value> = text
        .lines()
        .filter_map(|line| line.find('{').map(|start| &line[start..]))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let panics: Vec<_> = logged
        .iter()
        .filter(|line| line["event"] == "panic")
        .collect();
    assert_eq!(panics.len(), 1);
    assert_eq!(panics[0].as_object().unwrap().len(), 3);
    assert!(panics[0]["file"]
        .as_str()
        .unwrap()
        .ends_with("tests/business/sp001_logging.rs"));
    assert!(panics[0]["line"].is_u64());
}
