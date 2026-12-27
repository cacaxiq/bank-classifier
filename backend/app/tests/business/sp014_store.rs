//! SP-014/TC-3 with the real process: a store that is damaged is found before
//! anything is done with it, and it and the earlier copy stay as they are.
#![cfg(unix)]

use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::time::{Instant, SystemTime};

use rusqlite::Connection;
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::process::{
    command, command_killed_after, data_folder, logged, output_within, RunningProcess,
    FILE_TOO_LARGE,
};
use crate::sp003_import::mapping_shown;
use crate::sp015_store::{COPY, JOURNAL, LIMIT, STORE};
use crate::sp016_private::file;

const EARLIER_COPY: &str = "an earlier copy";

/// A stopped product with `rows` movements and a copy of an earlier update.
fn with_movements(rows: usize) -> TempDir {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    process.import(&account, &file("MARCADOR", rows));
    assert!(process.stop("INT").status.success());
    fs::write(folder.path().join(COPY), EARLIER_COPY).unwrap();
    folder
}

/// Overwrites the store from 40% to 80%.
fn damage(store: &Path) {
    let mut content = fs::read(store).unwrap();
    let length = content.len();
    content[length * 4 / 10..length * 8 / 10].fill(b'x');
    fs::write(store, content).unwrap();
}

/// Every file of the data that matters, with its time of change.
fn data(folder: &Path) -> Vec<(&'static str, Vec<u8>, SystemTime)> {
    [STORE, COPY, JOURNAL]
        .into_iter()
        .filter(|name| folder.join(name).exists())
        .map(|name| {
            let file = folder.join(name);
            let changed = fs::metadata(&file).unwrap().modified().unwrap();
            (name, fs::read(&file).unwrap(), changed)
        })
        .collect()
}

/// Starts the product, which must refuse and change nothing. The cause.
fn refused_untouched(folder: &Path) -> String {
    let before = data(folder);
    let output = output_within(command(folder).spawn().unwrap(), LIMIT);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert!(data(folder) == before, "a file of the data changed");
    let names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "instance.lock" && !before.iter().any(|(kept, ..)| kept == name))
        .collect();
    assert_eq!(names, [""; 0], "something was left in the folder");
    let lines = logged(&output.stdout);
    assert_eq!(lines.len(), 1);
    let cause = lines[0]["cause"].as_str().unwrap().to_string();
    // Nothing else: neither a path nor what the library says.
    assert_eq!(
        lines[0],
        json!({ "event": "start_refused", "cause": cause })
    );
    cause
}

// SP-014/TC-3
#[test]
fn sp014_tc3_a_store_damaged_in_the_middle_is_refused_untouched() {
    for is_pending in [false, true] {
        let folder = with_movements(2_000);
        let store = folder.path().join(STORE);
        if is_pending {
            Connection::open(&store)
                .unwrap()
                .execute("DELETE FROM applied_migrations", [])
                .unwrap();
        }
        damage(&store);
        // The second time shows that the first left nothing behind.
        for _ in 0..2 {
            assert_eq!(refused_untouched(folder.path()), "store_damaged");
        }
    }
}

// SP-014, Behavior 6: cut short, to nothing too, or with another first page.
#[test]
fn sp014_tc3_a_store_cut_short_or_without_its_first_page_is_never_opened() {
    let folder = with_movements(700);
    let store = folder.path().join(STORE);
    let whole = fs::read(&store).unwrap();
    let length = whole.len();
    for kept in [0, 1, 100, 4_096, length / 2, length - 4_096, length - 1] {
        fs::write(&store, &whole[..kept]).unwrap();
        let cause = refused_untouched(folder.path());
        let is_known = ["store_damaged", "store_unavailable"].contains(&cause.as_str());
        assert!(is_known, "{kept} bytes: {cause}");
    }
    for (from, to) in [(0, 16), (0, 4_096), (100, 4_096)] {
        let mut damaged = whole.clone();
        damaged[from..to].fill(b'x');
        fs::write(&store, &damaged).unwrap();
        let cause = refused_untouched(folder.path());
        let is_known = ["store_damaged", "store_unavailable"].contains(&cause.as_str());
        assert!(is_known, "{from} to {to}: {cause}");
    }
    fs::write(&store, &whole).unwrap();
    let process = RunningProcess::start(folder.path());
    assert_eq!(movements(&process), 700);
}

fn movements(process: &RunningProcess) -> u64 {
    let (status, page) = process.send_json("GET", "/api/transactions", &Value::Null);
    assert_eq!(status, 200);
    page["total_count"].as_u64().unwrap()
}

/// A store with `kept` movements and the journal of an import that was killed
/// in the middle of its commit. The store as it was before that.
fn cut_off_in_an_import(kept: usize) -> (TempDir, Vec<u8>) {
    let folder = with_movements(kept);
    let store = folder.path().join(STORE);
    let before = fs::read(&store).unwrap();
    let limited = command_killed_after(before.len() as u64 + 500_000, folder.path());
    let process = RunningProcess::spawn(limited, folder.path());
    let account = process.new_account("Outra");
    let marked = file("CORTADO", 5_000);
    let parts = [("account_id", account.as_bytes()), ("file", &marked[..])];
    let (_, preview) = process.post_statement("/api/imports/preview", &parts);
    let mapping = mapping_shown(&serde_json::from_str(&preview).unwrap()).to_string();
    let parts = [parts[0], parts[1], ("mapping", mapping.as_bytes())];
    assert_eq!(process.try_post_statement("/api/imports", &parts), None);
    let output = process.output_within(LIMIT);
    assert_eq!(output.status.signal(), Some(FILE_TOO_LARGE));
    assert!(folder.path().join(JOURNAL).exists());
    for name in [
        "session.address",
        "session.token",
        "session.html",
        "session.version",
    ] {
        fs::remove_file(folder.path().join(name)).unwrap();
    }
    (folder, before)
}

// SP-014/TC-3: SQLite undoes a journal in the store as soon as it reads it. A
// store that is damaged keeps both, and takes the backup that is put in its
// place, to which the journal does not belong.
#[test]
fn sp014_tc3_a_damaged_store_with_a_journal_is_untouched_and_can_be_replaced() {
    let (folder, before) = cut_off_in_an_import(2_000);
    let store = folder.path().join(STORE);
    let mut content = fs::read(&store).unwrap();
    content[before.len() * 4 / 10..before.len() * 8 / 10].fill(b'x');
    fs::write(&store, content).unwrap();
    assert_eq!(refused_untouched(folder.path()), "store_damaged");

    // A backup of another time: a store of another size.
    let backup = with_movements(300);
    fs::copy(backup.path().join(STORE), &store).unwrap();
    let process = RunningProcess::start(folder.path());
    assert_eq!(movements(&process), 300);
    process.stop("INT");
    assert!(!folder.path().join(JOURNAL).exists());
}

// The other side: a whole store with a journal is undone, as always.
#[test]
fn sp014_a_whole_store_with_a_journal_starts_as_before_the_cut() {
    let (folder, _) = cut_off_in_an_import(700);
    let process = RunningProcess::start(folder.path());
    assert_eq!(movements(&process), 700);
    process.stop("INT");
    assert!(!folder.path().join(JOURNAL).exists());
    assert_eq!(crate::sp016_private::found(folder.path(), "CORTADO"), 0);
}

/// SP-014/TC-3: the time of the check, measured and printed, not a gate.
/// `cargo test --release --test business sp014_tc3_time -- --nocapture`
#[test]
fn sp014_tc3_time_of_the_check_with_20_000_movements() {
    let folder = with_movements(20_000);
    let started = Instant::now();
    let process = RunningProcess::start(folder.path());
    let whole_start = started.elapsed();
    assert_eq!(movements(&process), 20_000);
    process.stop("INT");
    let connection = Connection::open(folder.path().join(STORE)).unwrap();
    let started = Instant::now();
    let answer: String = connection
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .unwrap();
    println!(
        "20000 movements: check {:?}, whole start {whole_start:?} (target 1 s)",
        started.elapsed()
    );
    assert_eq!(answer, "ok");
}
