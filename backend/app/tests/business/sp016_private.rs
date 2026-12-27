//! SP-016/TC-1: nothing of a deleted import is left in the data folder or in
//! what the real process wrote.
#![cfg(unix)]

use std::io::{Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::time::{Duration, Instant};

use axum::routing::get;
use axum::Router;
use bank_classifier::platform::store::Store;
use bank_classifier::testing::run_process_with;
use bank_classifier::testing::statements::Statement;
use bank_classifier_core::importing::DeleteImport;
use bank_classifier_core::ports::{CurrentOwner, StoreFailure};
use bank_classifier_core::shared::OwnerId;
use serde_json::{json, Value};

use crate::process::{
    child_command, command_after, command_killed_after, data_folder, file_size_limit, is_child,
    logged, RunningProcess, FILE_TOO_LARGE, KILLS,
};
use crate::sp002_store::allow_writing_before_the_commit;
use crate::sp003_import::mapping_shown;
use crate::sp006_contract::{category_of, RULES};
use crate::sp010_contract::import_address;
use crate::sp015_store::{JOURNAL, LIMIT, STORE};

/// The name `RunningProcess` gives every file it sends.
const FILE_NAME: &str = "segredo-do-nome.csv";

/// How many times `text` is in the files of `folder`, in any form it is kept.
pub fn found(folder: &Path, text: &str) -> usize {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| count(&entry.unwrap().path(), text))
        .sum()
}

fn count(file: &Path, text: &str) -> usize {
    std::fs::read(file)
        .unwrap()
        .windows(text.len())
        .filter(|window| window.eq_ignore_ascii_case(text.as_bytes()))
        .count()
}

pub fn file(marker: &str, rows: usize) -> Vec<u8> {
    (0..rows)
        .fold(Statement::checking(), |file, row| {
            let day = format!("{:02}-{:02}-2026", row % 28 + 1, row / 28 % 12 + 1);
            // Of different lengths, so that rows do not fill the same places.
            let tail = "X".repeat(row * 7 % 60);
            let description = format!("COMPRA {row:04} {marker} {tail}");
            file.movement(&day, &description, -100 - row as i64)
        })
        .exported()
}

// SP-016/TC-1: with one import and with others before and after it, small and
// of many pages.
#[test]
fn sp016_tc1_nothing_of_a_deleted_import_is_left_in_any_file() {
    for (before, deleted, after) in [(0, 1, 0), (3, 40, 3), (700, 1_500, 700), (900, 30, 900)] {
        let folder = data_folder();
        let process = RunningProcess::start(folder.path());
        let account = process.new_account("Conta");
        for rows in [before, after] {
            if rows > 0 {
                process.import(&account, &file("OUTRAFICA", rows / 2));
            }
        }
        let marked = process.import(&account, &file("MARCADOR", deleted));
        if after > 0 {
            process.import(&account, &file("DEPOISFICA", after));
        }
        assert!(found(folder.path(), "MARCADOR") >= 2 * deleted);
        let names = found(folder.path(), FILE_NAME);

        // A correction and a rule rewrite some of its rows.
        let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
        let category = &categories[0]["id"];
        let (_, page) = process.send_json("GET", "/api/transactions", &Value::Null);
        let address = category_of(page["items"][0]["id"].as_str().unwrap());
        let input = json!({ "category_id": category });
        assert_eq!(process.send_json("PUT", &address, &input).0, 200);
        let rule = json!({ "text": "COMPRA 00", "direction": "both", "category_id": category });
        assert_eq!(process.send_json("POST", RULES, &rule).0, 201);

        let import = marked["import"]["id"].as_str().unwrap();
        let (status, removed) = process.send_json("DELETE", &import_address(import), &Value::Null);
        assert_eq!(status, 200);
        assert_eq!(removed["removed_transactions"], deleted);
        for text in ["MARCADOR", import] {
            assert_eq!(found(folder.path(), text), 0, "{text} of {deleted} rows");
        }
        assert_eq!(found(folder.path(), FILE_NAME), names - 1);

        let output = process.stop("INT");
        assert!(output.stderr.is_empty());
        let written = String::from_utf8(output.stdout.clone())
            .unwrap()
            .to_lowercase();
        for secret in ["marcador", "segredo", "conta", "outrafica"] {
            assert!(!written.contains(secret), "{secret:?} was written");
        }
        for text in ["MARCADOR", import] {
            assert_eq!(found(folder.path(), text), 0, "{text} after the stop");
        }
        let mut line = logged(&output.stdout)
            .into_iter()
            .find(|line| line["event"] == "import_deleted")
            .unwrap();
        assert!(line["duration_ms"].is_u64());
        line.as_object_mut().unwrap().remove("duration_ms");
        assert_eq!(
            line,
            json!({ "event": "import_deleted", "import_id": import, "removed_count": deleted })
        );
    }
}

/// A store where an import of `rows` movements came and went. Its account.
pub fn with_a_deleted_import(folder: &Path, rows: usize) -> String {
    let process = RunningProcess::start(folder);
    let account = process.new_account("Conta");
    let import = process.import(&account, &file("SEGUNDO", rows));
    let address = import_address(import["import"]["id"].as_str().unwrap());
    assert_eq!(process.send_json("DELETE", &address, &Value::Null).0, 200);
    assert!(process.stop("INT").status.success());
    account
}

// C13 (security, cycle 06): undoing a commit does not clean the pages that were
// free before it, so the store must have none.
#[test]
fn sp016_tc1_nothing_of_an_import_that_did_not_fit_the_disk_is_left() {
    let folder = data_folder();
    let account = with_a_deleted_import(folder.path(), 9_000);
    // The store may grow to 6 MB: the limit stands for a full disk, and its
    // signal is ignored, so that the write fails. The profile of the coverage
    // tool would not fit either.
    let mut limited = command_after(
        &format!("{}; trap '' XFSZ", file_size_limit(6_144_000)),
        folder.path(),
    );
    limited.env("LLVM_PROFILE_FILE", "/dev/null");
    let process = RunningProcess::spawn(limited, folder.path());
    let marked = file("MARCADOR", 25_000);
    let parts = [("account_id", account.as_bytes()), ("file", &marked[..])];
    let (_, preview) = process.post_statement("/api/imports/preview", &parts);
    let preview: Value = serde_json::from_str(&preview).unwrap();
    let mapping = mapping_shown(&preview).to_string();
    let parts = [parts[0], parts[1], ("mapping", mapping.as_bytes())];
    let (status, _) = process.post_statement("/api/imports", &parts);
    assert_eq!(status, 500);
    assert_eq!(found(folder.path(), "MARCADOR"), 0, "after the failure");
    let (_, history) = process.send_json("GET", "/api/imports", &Value::Null);
    assert_eq!(history["total_count"], 0);
    process.stop("INT");
    assert_eq!(found(folder.path(), "MARCADOR"), 0, "after the stop");
}

/// The file the next process makes when it has written half of its work.
const HALF_WRITTEN: &str = "half-written";

/// Not a test by itself: the process the next test starts, with a route that
/// deletes the largest import and stops half-way through the commit.
#[test]
fn half_deletion_child() {
    struct Owner;
    impl CurrentOwner for Owner {
        fn current_owner(&self) -> OwnerId {
            OwnerId::new("00000000-0000-4000-8000-000000000001")
        }
    }
    fn half_deletion(store: &Store) -> Result<(), StoreFailure> {
        store.unit_of_work(|unit| {
            allow_writing_before_the_commit(unit);
            let largest: String = unit
                .connection()
                .query_row(
                    "SELECT id FROM imports ORDER BY added_count DESC LIMIT 1",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let deletion = DeleteImport {
                accounts: unit,
                imports: unit,
                current_owner: &Owner,
            };
            assert!(deletion.run(&largest)?.is_some());
            unit.connection().cache_flush().unwrap();
            let folder = std::env::var_os("BANK_CLASSIFIER_DATA_DIR").unwrap();
            std::fs::write(Path::new(&folder).join(HALF_WRITTEN), "").unwrap();
            loop {
                std::thread::sleep(Duration::from_secs(60));
            }
        })
    }
    if !is_child() {
        return;
    }
    let _ = run_process_with(|store| {
        let store = store.clone();
        Router::new().route(
            "/api/half-deletion",
            get(|| async {
                let work = tokio::task::spawn_blocking(move || half_deletion(&store));
                work.await.unwrap().unwrap();
            }),
        )
    });
}

/// Two imports, the last one with the marker.
fn with_two_imports(folder: &Path, kept: usize, marked: usize) {
    let process = RunningProcess::start(folder);
    let account = process.new_account("Conta");
    process.import(&account, &file("OUTRAFICA", kept));
    process.import(&account, &file("MARCADOR", marked));
    assert!(process.stop("INT").status.success());
}

/// Deletes the last import for good.
fn delete_the_marked(folder: &Path) {
    let process = RunningProcess::start(folder);
    let (_, history) = process.send_json("GET", "/api/imports", &Value::Null);
    let marked = &history["items"][0];
    let address = import_address(marked["id"].as_str().unwrap());
    let (status, removed) = process.send_json("DELETE", &address, &Value::Null);
    assert_eq!(status, 200);
    assert_eq!(removed["removed_transactions"], marked["added_count"]);
    assert_eq!(found(folder, "MARCADOR"), 0);
    process.stop("INT");
}

// Behavior 2, when the process is killed half-way through the commit of a
// deletion: the next start brings the whole import back, and it can be
// deleted again.
#[test]
fn sp016_a_deletion_killed_in_the_middle_is_undone_by_the_next_start() {
    let folder = data_folder();
    with_two_imports(folder.path(), 300, 2_000);
    let store = folder.path().join(STORE);
    let journal = folder.path().join(JOURNAL);
    let before = std::fs::read(&store).unwrap();
    let running = RunningProcess::spawn(
        child_command("sp016_private::half_deletion_child", folder.path()),
        folder.path(),
    );
    let mut stream = running.connect();
    let head = format!(
        "GET /api/half-deletion HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\r\n",
        running.port,
        running.token()
    );
    stream.write_all(head.as_bytes()).unwrap();
    let limit = Instant::now() + LIMIT;
    while !folder.path().join(HALF_WRITTEN).exists() {
        assert!(Instant::now() < limit, "nothing was written");
        std::thread::sleep(Duration::from_millis(10));
    }
    let half = std::fs::read(&store).unwrap();
    assert!(half.len() == before.len() && half != before);
    running.signal("KILL");
    running.output_within(LIMIT);
    assert!(journal.exists(), "cut in the middle");
    assert_eq!(count(&store, "MARCADOR"), 0, "already gone from the store");

    assert!(RunningProcess::start(folder.path())
        .stop("INT")
        .status
        .success());
    assert!(!journal.exists());
    assert!(std::fs::read(&store).unwrap() == before, "as it was");
    delete_the_marked(folder.path());
}

/// Asks for the deletion of the newest import, of `deleted` movements, in a
/// process that the system ends when it writes after `place`.
fn delete_until_killed(folder: &Path, place: usize, deleted: usize) {
    let running = RunningProcess::spawn(command_killed_after(place as u64, folder), folder);
    let (_, history) = running.send_json("GET", "/api/imports", &Value::Null);
    let marked = &history["items"][0];
    assert_eq!(marked["added_count"], deleted);
    let address = import_address(marked["id"].as_str().unwrap());
    let mut stream = running.connect();
    let head = format!(
        "DELETE {address} HTTP/1.1\r\nHost: 127.0.0.1:{0}\r\n\
         Origin: http://127.0.0.1:{0}\r\nAuthorization: Bearer {1}\r\n\r\n",
        running.port,
        running.token()
    );
    stream.write_all(head.as_bytes()).unwrap();
    // Ends when the process does, with an error or without a byte.
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    assert!(
        !answer.starts_with(b"HTTP/1.1 200"),
        "the deletion was not cut off"
    );
    let output = running.output_within(LIMIT);
    assert_eq!(output.status.signal(), Some(FILE_TOO_LARGE));
}

// The same with the product alone. The system ends it at the first page it
// writes after 60% of the store: the pages are written in their order, so the
// ones before are written and the ones after are not. The import that stays is
// the larger one, so that the journal, written before, is smaller than that.
#[test]
fn sp016_a_large_deletion_killed_half_way_is_undone_by_the_next_start() {
    const KEPT: usize = 12_000;
    const DELETED: usize = 3_000;
    let folder = data_folder();
    with_two_imports(folder.path(), KEPT, DELETED);
    let store = folder.path().join(STORE);
    let journal = folder.path().join(JOURNAL);
    let whole = std::fs::read(&store).unwrap();
    let place = whole.len() / 5 * 3;
    let is_half = (0..KILLS).any(|_| {
        delete_until_killed(folder.path(), place, DELETED);
        let half = std::fs::read(&store).unwrap();
        let is_half = journal.exists() && half[..place] != whole[..place];
        if is_half {
            assert_eq!(half.len(), whole.len());
            assert!(half[place + 4096..] == whole[place + 4096..]);
        } else {
            // Already undone when the process was gone.
            let process = RunningProcess::start(folder.path());
            assert!(process.stop("INT").status.success());
            assert!(std::fs::read(&store).unwrap() == whole, "as it was");
        }
        is_half
    });
    assert!(is_half, "never found with only some of its pages written");

    let process = RunningProcess::start(folder.path());
    let (_, history) = process.send_json("GET", "/api/imports", &Value::Null);
    let (_, page) = process.send_json("GET", "/api/transactions?limit=1", &Value::Null);
    process.stop("INT");
    assert_eq!(history["total_count"], 2);
    assert_eq!(page["total_count"], KEPT + DELETED);
    assert!(!journal.exists());
    assert!(std::fs::read(&store).unwrap() == whole, "as it was");
    delete_the_marked(folder.path());
}
