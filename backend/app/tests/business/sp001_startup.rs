//! SP-001/TC-2 and Behavior 3: what the process accepts, leaves on disk and
//! says when it starts and stops.

use std::time::Duration;

use serde_json::Value;

use crate::process::{command, data_folder, output_within};

/// Runs a start that must be refused and returns the logged cause.
fn refused_cause(set: impl Fn(&mut std::process::Command)) -> String {
    let folder = data_folder();
    let mut command = command(folder.path());
    set(&mut command);
    let output = output_within(command.spawn().unwrap(), Duration::from_secs(20));
    assert!(!output.status.success());
    assert!(output.stderr.is_empty());
    assert!(
        !folder.path().join("session.token").exists(),
        "a refused start leaves no token"
    );
    let line: Value = serde_json::from_slice(&output.stdout).expect("exactly one JSON line");
    assert_eq!(line["event"], "start_refused");
    line["cause"].as_str().unwrap().to_string()
}

// SP-001/TC-2
#[test]
fn sp001_tc2_an_address_other_than_127_0_0_1_stops_the_start() {
    for address in [
        "0.0.0.0",
        "::",
        "localhost",
        "192.168.1.10",
        "::1",
        "127.0.0.2",
    ] {
        let cause = refused_cause(|command| {
            command.env("BANK_CLASSIFIER_ADDRESS", address);
        });
        assert_eq!(cause, "listen_address_not_loopback", "{address}");
    }
}

// SP-001, Behavior 2
#[test]
fn sp001_an_invalid_setting_stops_the_start_with_a_code() {
    for port in ["http", "0", "65536"] {
        let cause = refused_cause(|command| {
            command.env("BANK_CLASSIFIER_PORT", port);
        });
        assert_eq!(cause, "setting_invalid", "{port}");
    }
    let folder = refused_cause(|command| {
        command.env("BANK_CLASSIFIER_DATA_DIR", "relative");
    });
    assert_eq!(folder, "setting_invalid");
}

// SP-001, Behavior 2: a value that is not valid text is refused, not ignored.
#[cfg(unix)]
#[test]
fn sp001_a_setting_that_is_not_text_is_refused_not_replaced_by_the_default() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let cause = refused_cause(|command| {
        command.env("BANK_CLASSIFIER_ADDRESS", OsStr::from_bytes(b"\xff"));
    });
    assert_eq!(cause, "listen_address_not_loopback");
    let cause = refused_cause(|command| {
        command.env("BANK_CLASSIFIER_DATA_DIR", OsStr::from_bytes(b"/tmp/\xff"));
    });
    assert_eq!(cause, "setting_invalid");
}

// SP-001, Behavior 3
#[test]
fn sp001_a_folder_that_cannot_be_used_or_a_busy_port_stops_the_start_with_a_code() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let folder = refused_cause(|command| {
        command.env("BANK_CLASSIFIER_DATA_DIR", file.path().join("inside"));
    });
    assert_eq!(folder, "data_folder_unavailable");

    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let busy = refused_cause(|command| {
        command.env("BANK_CLASSIFIER_PORT", port.to_string());
    });
    assert_eq!(busy, "port_unavailable");
}

// SP-001, Behavior 3
#[cfg(unix)]
#[test]
fn sp001_the_token_file_is_owner_only_new_at_each_start_and_gone_after_a_stop() {
    use crate::process::RunningProcess;
    use std::os::unix::fs::PermissionsExt;

    let parent = data_folder();
    let data_dir = parent.path().join("data");
    let token_file = data_dir.join("session.token");
    let mode =
        |path: &std::path::Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;

    let mut tokens = Vec::new();
    for signal in ["INT", "TERM"] {
        let running = RunningProcess::start(&data_dir);
        assert_eq!(mode(&data_dir), 0o700);
        assert_eq!(mode(&token_file), 0o600);
        tokens.push(std::fs::read_to_string(&token_file).unwrap());
        let output = running.stop(signal);
        assert!(output.status.success(), "{signal}");
        assert!(!token_file.exists(), "{signal}");
    }
    assert_ne!(tokens[0], tokens[1]);

    // A file left by a crash is replaced, whatever its permissions were.
    std::fs::write(&token_file, "left behind").unwrap();
    std::fs::set_permissions(&token_file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let running = RunningProcess::start(&data_dir);
    assert_eq!(mode(&token_file), 0o600);
    assert_eq!(std::fs::read_to_string(&token_file).unwrap().len(), 64);
    drop(running);
}
