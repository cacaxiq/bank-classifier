//! SP-015/TC-4, TC-5, TC-6 and TC-11 with the real process: a store of a
//! newer program, a copy cut short, permissions and an import cut off.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::process::{command, command_after, data_folder, logged, output_within, RunningProcess};
use crate::sp003_import::{mapping, IMPORT};
use crate::sp016_private::{found, with_a_deleted_import};

pub const STORE: &str = "bank-classifier.sqlite";
pub const COPY: &str = "bank-classifier.sqlite.before-migration";
const PARTIAL_COPY: &str = "bank-classifier.sqlite.before-migration.partial";
pub const JOURNAL: &str = "bank-classifier.sqlite-journal";
pub const LIMIT: Duration = Duration::from_secs(60);

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// A folder with the store of a product that was used and stopped.
pub fn used_folder(account: &str) -> tempfile::TempDir {
    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    running.new_account(account);
    assert!(running.stop("INT").status.success());
    folder
}

/// Makes the store look updated by a later program.
pub fn update_by_a_newer_program(folder: &Path) {
    Connection::open(folder.join(STORE))
        .unwrap()
        .execute(
            "INSERT INTO applied_migrations VALUES (9999, '2030-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
}

fn refusal(mut command: std::process::Command) -> Value {
    let output = output_within(command.spawn().unwrap(), LIMIT);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let lines = logged(&output.stdout);
    assert_eq!(lines.len(), 1);
    lines[0].clone()
}

// SP-015/TC-4
#[test]
fn sp015_tc4_the_store_of_a_newer_program_is_refused_untouched() {
    let folder = used_folder("Conta");
    update_by_a_newer_program(folder.path());
    fs::write(folder.path().join(COPY), "an earlier copy").unwrap();
    let before = fs::read(folder.path().join(STORE)).unwrap();
    assert_eq!(
        refusal(command(folder.path())),
        json!({ "event": "start_refused", "cause": "store_newer_than_program" })
    );
    assert!(fs::read(folder.path().join(STORE)).unwrap() == before);
    assert_eq!(
        fs::read(folder.path().join(COPY)).unwrap(),
        b"an earlier copy"
    );
}

// SP-015/TC-5: the copy stops in the middle, as on a full disk.
#[test]
fn sp015_tc5_a_copy_cut_short_is_removed_and_nothing_is_migrated() {
    let folder = data_folder();
    let store = folder.path().join(STORE);
    Connection::open(&store)
        .unwrap()
        .execute_batch(
            "CREATE TABLE older (kept BLOB); INSERT INTO older VALUES (randomblob(1000000));",
        )
        .unwrap();
    let before = fs::read(&store).unwrap();
    // Of an earlier update.
    fs::write(folder.path().join(COPY), "an earlier copy").unwrap();
    // No file may grow over 64 blocks; the signal for it is ignored, so that
    // the write fails. Under coverage the profile would not fit either, and its
    // tool would say so on the error output, so this process writes none.
    let mut limited = command_after("trap '' XFSZ; ulimit -f 64", folder.path());
    limited.env("LLVM_PROFILE_FILE", "/dev/null");
    assert_eq!(
        refusal(limited),
        json!({ "event": "start_refused", "cause": "migration_copy_failed",
                "failure": "store_unavailable" })
    );
    assert!(fs::read(&store).unwrap() == before);
    let partial = folder.path().join(PARTIAL_COPY);
    assert!(!partial.exists(), "no partial copy");
    let copy = fs::read(folder.path().join(COPY)).unwrap();
    assert!(copy == b"an earlier copy", "the earlier copy is gone");

    // With room again the same start works.
    RunningProcess::start(folder.path());
    assert!(fs::read(folder.path().join(COPY)).unwrap() == before);
    assert_eq!(mode(&folder.path().join(COPY)), 0o600);
    assert!(!partial.exists());
}

// SP-015/TC-6
#[test]
fn sp015_tc6_the_store_and_its_copy_are_taken_back_from_others() {
    let folder = used_folder("Conta");
    let files = [STORE, COPY].map(|name| folder.path().join(name));
    fs::copy(&files[0], &files[1]).unwrap();
    for file in &files {
        fs::set_permissions(file, Permissions::from_mode(0o644)).unwrap();
    }
    let output = RunningProcess::start(folder.path()).stop("INT");
    for file in &files {
        assert_eq!(mode(file), 0o600, "{file:?}");
    }
    let warned = logged(&output.stdout)
        .iter()
        .any(|line| line["event"] == "warning");
    assert!(!warned, "it could be done, so there is nothing to say");
}

// SP-015/TC-11
#[test]
fn sp015_tc11_an_import_cut_off_is_there_whole_or_not_at_all() {
    const ROWS: usize = 49_000;
    let mut file = "Data;Descrição;Montante\n".to_string();
    for row in 0..ROWS {
        file += &format!("05-03-2026;COMPRA {row} LOJA INVENTADA;-1,00\n");
    }
    let columns = mapping(1, "Data", "Descrição", "Montante").to_string();

    // The store is written only by the commit, so the kill may come late: it is
    // tried until one comes in the middle.
    let mut cut = 0;
    for signal in std::iter::repeat_n("KILL", 20).chain(["INT"]) {
        if signal == "KILL" && cut > 0 {
            continue;
        }
        let folder = data_folder();
        let store = folder.path().join(STORE);
        let account = with_a_deleted_import(folder.path(), 9_000);
        let running = RunningProcess::start(folder.path());
        let size = || fs::metadata(&store).unwrap().len();
        let before = size();
        std::thread::scope(|scope| {
            let sent = scope.spawn(|| {
                let parts = [
                    ("account_id", account.as_bytes()),
                    ("file", file.as_bytes()),
                    ("mapping", columns.as_bytes()),
                ];
                running.post_statement(IMPORT, &parts)
            });
            let limit = Instant::now() + LIMIT;
            while size() == before {
                assert!(Instant::now() < limit, "nothing was written");
                std::thread::sleep(Duration::from_millis(1));
            }
            running.signal(signal);
            // The answer may never come.
            let _ = sent.join();
        });
        let output = running.output_within(LIMIT);
        let is_cut = folder.path().join(JOURNAL).exists();
        cut += u32::from(is_cut);
        if signal == "KILL" {
            assert_eq!(output.status.code(), None);
        } else {
            assert!(!is_cut);
            assert_eq!(output.status.code(), Some(0));
        }

        assert!(RunningProcess::start(folder.path())
            .stop("INT")
            .status
            .success());
        assert!(!folder.path().join(JOURNAL).exists());
        let connection = Connection::open(&store).unwrap();
        let answer = |sql: &str| -> String {
            connection
                .query_row(sql, [], |row| row.get::<_, rusqlite::types::Value>(0))
                .map(|value| match value {
                    rusqlite::types::Value::Integer(number) => number.to_string(),
                    rusqlite::types::Value::Text(text) => text,
                    other => panic!("{other:?}"),
                })
                .unwrap()
        };
        assert_eq!(answer("PRAGMA integrity_check"), "ok");
        assert_eq!(answer("SELECT count(*) FROM accounts"), "1");
        let imports = answer("SELECT count(*) FROM imports");
        let rows = match imports.as_str() {
            "1" if !is_cut => ROWS,
            "0" if is_cut => 0,
            other => panic!("{signal}: {other} imports"),
        };
        for table in ["transactions", "category_assignments"] {
            let count = answer(&format!("SELECT count(*) FROM {table}"));
            assert_eq!(count, rows.to_string(), "{signal}: {table}");
        }
        // C13: the next start leaves nothing of what was cut off.
        if is_cut {
            assert_eq!(found(folder.path(), "LOJA INVENTADA"), 0);
        }
    }
    assert_eq!(cut, 1, "no kill came in the middle");
}
