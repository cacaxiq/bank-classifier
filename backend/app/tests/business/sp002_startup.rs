//! SP-002/TC-7, TC-9, TC-10, TC-11 and TC-13: the port, the one instance per
//! data folder, the stop and what happens when a request fails badly.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use axum::http::header::HOST;
use axum::routing::{get, post};
use axum::Router;
use axum_test::TestServer;
use bank_classifier::platform::settings::DATA_DIR_VARIABLE;
use bank_classifier::testing::{free_port, run_process_with, start_with};
use serde_json::Value;

use crate::process::{
    child_command, command, data_folder, is_child, logged, output_within, RunningProcess,
};

const SESSION_FILES: [&str; 2] = ["session.address", "session.token"];
const LIMIT: Duration = Duration::from_secs(20);

fn session_files(folder: &Path) -> Vec<String> {
    SESSION_FILES
        .iter()
        .filter_map(|name| fs::read_to_string(folder.join(name)).ok())
        .collect()
}

/// Every file of the folder with its content and time of change.
fn snapshot(folder: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    let mut files: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
                entry.metadata().unwrap().modified().unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

// SP-002/TC-7
#[test]
fn sp002_tc7_a_second_start_on_the_same_folder_changes_nothing() {
    let folder = data_folder();
    let first = RunningProcess::start(folder.path());
    let before = snapshot(folder.path());

    for port in [None, Some(free_port()), Some(first.port)] {
        let mut second = command(folder.path());
        if let Some(port) = port {
            second.env("BANK_CLASSIFIER_PORT", port.to_string());
        }
        let output = output_within(second.spawn().unwrap(), LIMIT);
        assert!(!output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        // Captured output is not a terminal: neither sentence nor token.
        assert_eq!(
            text,
            "{\"cause\":\"already_running\",\"event\":\"start_refused\"}\n"
        );
    }

    assert_eq!(snapshot(folder.path()), before);
    assert_eq!(first.session_status().as_deref(), Some("204"));
}

// SP-002/TC-7
#[test]
fn sp002_tc7_a_fixed_port_that_is_taken_leaves_no_session_file() {
    let folder = data_folder();
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let mut refused = command(folder.path());
    refused.env("BANK_CLASSIFIER_PORT", port.to_string());
    let output = output_within(refused.spawn().unwrap(), LIMIT);
    assert!(!output.status.success());
    assert_eq!(logged(&output.stdout)[0]["cause"], "port_unavailable");
    let names: Vec<_> = snapshot(folder.path())
        .into_iter()
        .map(|(name, ..)| name)
        .collect();
    assert_eq!(names, ["instance.lock"], "nothing but the lock was made");

    // The lock went with the process.
    RunningProcess::start(folder.path());
}

// SP-002, Behavior 1a: the port that was set is the one used.
#[test]
fn sp002_a_port_that_was_set_is_used() {
    let folder = data_folder();
    let port = free_port();
    let mut fixed = command(folder.path());
    fixed.env("BANK_CLASSIFIER_PORT", port.to_string());
    assert_eq!(RunningProcess::spawn(fixed, folder.path()).port, port);
}

// SP-002/TC-9 (address, `Host` and `Origin`)
#[test]
fn sp002_tc9_each_instance_has_its_own_port_and_answers_on_no_other() {
    let folders = [data_folder(), data_folder()];
    let running = folders
        .each_ref()
        .map(|folder| RunningProcess::start(folder.path()));
    let [first, second] = &running;
    assert_ne!(first.port, second.port);
    assert_eq!(
        session_files(folders[0].path())[0],
        format!("http://127.0.0.1:{}", first.port)
    );
    for name in ["session.address", "session.token", "instance.lock"] {
        assert_eq!(mode(&folders[0].path().join(name)), 0o600, "{name}");
    }

    let (own, other) = (first.port, second.port);
    let ask = |method: &str, host: u16, origin: u16| {
        let answer = first.send(&format!(
            "{method} /api/session HTTP/1.1\r\nHost: 127.0.0.1:{host}\r\n\
             Origin: http://127.0.0.1:{origin}\r\nAuthorization: Bearer {}",
            first.token()
        ));
        answer[9..12].to_string()
    };
    assert_eq!(ask("GET", own, own), "204");
    assert_eq!(ask("GET", other, own), "403");
    assert_eq!(ask("POST", own, other), "403");
    assert_eq!(ask("POST", own, own), "404", "past the origin check");
}

// SP-002, Behavior 1a
#[test]
fn sp002_session_files_left_by_a_killed_process_are_replaced() {
    let folder = data_folder();
    let killed = RunningProcess::start(folder.path());
    let left = session_files(folder.path());
    drop(killed);
    assert_eq!(session_files(folder.path()), left, "a kill leaves them");

    let next = RunningProcess::start(folder.path());
    let now = session_files(folder.path());
    assert_eq!(now.len(), 2);
    assert_ne!(now[1], left[1]);
    let output = next.stop("TERM");
    assert!(output.status.success());
    assert!(session_files(folder.path()).is_empty());
}

/// Checks a stop that had to cut something off.
fn assert_cut_off(output: &std::process::Output, folder: &Path) {
    assert_eq!(output.status.code(), Some(0));
    assert!(session_files(folder).is_empty());
    let lines = logged(&output.stdout);
    let last = lines.last().unwrap();
    assert_eq!(last["event"], "app_stopped");
    assert_eq!(last["cause"], "stop_deadline_reached");
}

// SP-002/TC-10
#[test]
fn sp002_tc10_half_a_request_does_not_hold_the_stop() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let mut half = running.connect();
    half.write_all(b"GET /api/hea").unwrap();
    // A request answered on another connection: the half one has been read.
    assert_eq!(running.session_status().as_deref(), Some("204"));

    let asked = Instant::now();
    running.signal("INT");
    let output = running.output_within(LIMIT);
    let took = asked.elapsed();
    assert!(took < Duration::from_secs(7), "{took:?}");
    assert!(
        took > Duration::from_secs(4),
        "requests get their time: {took:?}"
    );
    assert_cut_off(&output, folder.path());
}

// SP-002/TC-10
#[test]
fn sp002_tc10_a_second_interrupt_ends_the_wait() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let mut half = running.connect();
    half.write_all(b"GET /api/hea").unwrap();
    assert_eq!(running.session_status().as_deref(), Some("204"));

    running.signal("INT");
    std::thread::sleep(Duration::from_millis(500));
    let again = Instant::now();
    running.signal("INT");
    let output = running.output_within(LIMIT);
    let took = again.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
    assert_cut_off(&output, folder.path());
}

// SP-002, Behavior 1b: an open connection without a request holds nothing.
#[test]
fn sp002_tc10_a_stop_with_nothing_in_progress_is_immediate() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let mut idle = running.connect();
    write!(
        idle,
        "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
        running.port
    )
    .unwrap();
    assert!(idle.read(&mut [0; 1024]).unwrap() > 0);

    let asked = Instant::now();
    let output = running.stop("TERM");
    assert!(asked.elapsed() < Duration::from_secs(2));
    let lines = logged(&output.stdout);
    assert_eq!(
        lines.last().unwrap(),
        &serde_json::json!({ "event": "app_stopped" })
    );
}

/// Written in the data folder when the thread below is blocked.
const BLOCKING: &str = "blocking";

/// Not a test by itself: the process the next test starts, with a handler
/// that never returns on a blocking thread.
#[test]
fn blocking_child() {
    if !is_child() {
        return;
    }
    let extra = Router::new().route(
        "/api/blocks",
        get(|| async {
            tokio::task::spawn_blocking(|| {
                let folder = std::env::var_os(DATA_DIR_VARIABLE).unwrap();
                fs::write(Path::new(&folder).join(BLOCKING), "").unwrap();
                loop {
                    std::thread::sleep(Duration::from_secs(60));
                }
            })
            .await
            .unwrap()
        }),
    );
    let code = run_process_with(|_| extra);
    assert_eq!(
        format!("{code:?}"),
        format!("{:?}", std::process::ExitCode::SUCCESS)
    );
}

// SP-002/TC-10: dropping the runtime would wait for the thread.
#[test]
fn sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop() {
    let folder = data_folder();
    let running = RunningProcess::spawn(
        child_command("sp002_startup::blocking_child", folder.path()),
        folder.path(),
    );
    let mut stream = running.connect();
    write!(
        stream,
        "GET /api/blocks HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\r\n",
        running.port,
        running.token()
    )
    .unwrap();
    // An answer on another connection does not say that this request was read:
    // each connection has its own task, and a busy computer starts them in any
    // order. A stop that comes before it has nothing to wait for.
    let limit = Instant::now() + LIMIT;
    while !folder.path().join(BLOCKING).exists() {
        assert!(Instant::now() < limit, "the handler did not begin");
        std::thread::sleep(Duration::from_millis(10));
    }

    let asked = Instant::now();
    running.signal("INT");
    let output = running.output_within(LIMIT);
    assert!(asked.elapsed() < Duration::from_secs(7));
    assert_cut_off(&output, folder.path());
}

// SP-002, Behavior 1b: never swallowed, and the process still ends well.
#[test]
fn sp002_a_session_file_that_cannot_be_removed_is_logged() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let address = folder.path().join("session.address");
    fs::remove_file(&address).unwrap();
    fs::create_dir(&address).unwrap();
    let output = running.stop("INT");
    assert_eq!(output.status.code(), Some(0));
    assert!(!folder.path().join("session.token").exists());
    let warnings: Vec<_> = logged(&output.stdout)
        .into_iter()
        .filter(|line| line["event"] == "warning")
        .collect();
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0]["cause"], "token_file_unavailable");
}

// SP-002/TC-11
#[test]
fn sp002_tc11_a_folder_open_to_others_is_reported_without_its_path() {
    for (folder_mode, reported) in [
        (0o700, false),
        (0o711, false),
        (0o704, true),
        (0o702, true),
        (0o740, true),
        (0o720, true),
    ] {
        let parent = data_folder();
        let folder = parent.path().join("chosen-folder");
        fs::create_dir(&folder).unwrap();
        fs::set_permissions(&folder, Permissions::from_mode(folder_mode)).unwrap();
        let output = RunningProcess::start(&folder).stop("INT");
        let found = logged(&output.stdout)
            .iter()
            .any(|line| line["cause"] == "data_folder_readable_by_others");
        assert_eq!(found, reported, "{folder_mode:o}");
        assert!(!String::from_utf8_lossy(&output.stdout).contains("chosen-folder"));
        assert_eq!(mode(&folder), folder_mode, "the folder is left as it is");
    }
}

// SP-002/TC-13
#[tokio::test]
async fn sp002_tc13_a_panic_is_answered_with_the_protection_headers() {
    async fn panics() {
        panic!("secret-content");
    }
    let folder = data_folder();
    let app = start_with(folder.path(), |_| {
        Router::new().route("/api/panics", post(panics).get(panics))
    });
    let server = TestServer::new(app.router.clone());
    let ask = |path: &'static str| {
        server
            .get(path)
            .add_header(HOST, format!("127.0.0.1:{}", app.port))
            .add_header("authorization", format!("Bearer {}", app.token))
    };
    let response = ask("/api/panics").await;
    assert_eq!(response.status_code(), 500);
    assert_eq!(response.header("content-type"), "application/problem+json");
    assert_eq!(response.header("cache-control"), "no-store");
    assert_eq!(response.header("x-content-type-options"), "nosniff");
    assert!(response
        .maybe_header("content-security-policy")
        .is_some_and(|value| value.to_str().unwrap().contains("default-src 'none'")));
    let body: Value = serde_json::from_str(&response.text()).unwrap();
    assert_eq!(body["code"], "unexpected_error");
    assert_eq!(body["status"], 500);
    assert!(!response.text().contains("secret-content"));

    ask("/api/health").await.assert_status_ok();
}

// SP-002, Behavior 1e: a client that goes away is not a body too large.
#[test]
fn sp002_a_body_cut_off_by_the_client_is_logged_as_unreadable() {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let (port, token) = (running.port, running.token());
    let head = |length: &str| {
        format!(
            "POST /api/session HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: application/json\r\n{length}\r\n\r\n"
        )
    };
    let (done, wait) = mpsc::channel();
    for request in [
        head("Content-Length: 100") + "{",
        // Without a declared length the limit is met while reading.
        head("Transfer-Encoding: chunked") + "5000\r\n" + &"x".repeat(0x5000) + "\r\n0\r\n\r\n",
    ] {
        let mut stream = running.connect();
        let done = done.clone();
        std::thread::spawn(move || {
            stream.write_all(request.as_bytes()).unwrap();
            stream.shutdown(std::net::Shutdown::Write).unwrap();
            let _ = stream.read_to_end(&mut Vec::new());
            done.send(()).unwrap();
        });
        wait.recv_timeout(LIMIT).unwrap();
    }
    let output = running.stop("INT");
    let causes: Vec<_> = logged(&output.stdout)
        .iter()
        .filter(|line| line["method"] == "POST")
        .map(|line| line["cause"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(causes, ["body_unreadable", "body_too_large"]);
}
