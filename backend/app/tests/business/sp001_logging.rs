//! SP-001/TC-6: nothing but event names, numbers and codes is ever written.
#![cfg(unix)]

use std::process::Output;

use axum::routing::get;
use axum::Router;
use bank_classifier::testing::run_process_with;
use serde_json::Value;

use crate::process::{child_command, data_folder, is_child, logged, RunningProcess};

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
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let (port, token) = (running.port, running.token());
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
        // `RunningProcess` asks for the session once, to know it is up.
        .skip(1)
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

/// Not a test by itself: the process the next test starts. It is the product
/// with one extra route whose handler panics with the token and "file
/// content" in the message.
#[test]
fn panic_child() {
    if !is_child() {
        return;
    }
    let folder = std::env::var("BANK_CLASSIFIER_DATA_DIR").unwrap();
    let token_file = std::path::Path::new(&folder).join("session.token");
    let _ = run_process_with(|_| {
        Router::new().route(
            "/provoked-panic",
            get(|| async move {
                let token = std::fs::read_to_string(token_file).unwrap();
                if !token.is_empty() {
                    panic!("secret-content {token}");
                }
            }),
        )
    });
}

// SP-001/TC-6, SP-002/TC-13
#[test]
fn sp001_tc6_a_provoked_panic_leaves_only_file_and_line() {
    let folder = data_folder();
    let running = RunningProcess::spawn(
        child_command("sp001_logging::panic_child", folder.path()),
        folder.path(),
    );
    let (port, token) = (running.port, running.token());
    let ask = |path: &str| running.send(&format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}"));
    assert!(ask("/provoked-panic").contains("unexpected_error"));
    // The panic is contained: the process still answers.
    assert!(ask("/api/health").contains(" 200 "));
    let output = running.stop("INT");
    assert!(output.status.success());
    assert_absent(&output, &["secret-content", "panicked at", &token]);

    let logged = logged(&output.stdout);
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
    let failed = logged
        .iter()
        .find(|line| line["route"] == "/provoked-panic")
        .expect("the request line of the panic, with its route template");
    assert_eq!(failed["status"], 500);
    assert_eq!(failed["cause"], "handler_panicked");
}
