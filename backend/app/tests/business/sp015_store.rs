//! SP-015/TC-4, TC-5, TC-6 and TC-11 with the real process: a store of a
//! newer program, a copy cut short, permissions and an import cut off.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::net::{Ipv4Addr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::process::{
    command, command_after, command_killed_after, data_folder, file_size_limit, logged,
    output_within, RunningProcess, FILE_TOO_LARGE, KILLS,
};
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

/// Whether the store is as it was, apart from what each start writes in it:
/// the run, and the change counter, which SQLite keeps twice (SP-014).
pub fn is_same_data(store: &Path, before: &[u8]) -> bool {
    let without = |mut store: Vec<u8>| {
        for place in [24, 68, 92] {
            store[place..place + 4].fill(0);
        }
        store
    };
    without(fs::read(store).unwrap()) == without(before.to_vec())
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
    // No file may grow over 32 kB; the signal for it is ignored, so that
    // the write fails. Under coverage the profile would not fit either, and its
    // tool would say so on the error output, so this process writes none.
    let mut limited = command_after(
        &format!("{}; trap '' XFSZ", file_size_limit(32 * 1024)),
        folder.path(),
    );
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

const ROWS: usize = 5_000;

/// Sends an import of `ROWS` movements. The status; nothing when the process
/// ended before it answered.
fn send_import(running: &RunningProcess, account: &str) -> Option<u16> {
    let mut file = "Data;Descrição;Montante\n".to_string();
    for row in 0..ROWS {
        file += &format!("05-03-2026;COMPRA {row} LOJA INVENTADA;-1,00\n");
    }
    let columns = mapping(1, "Data", "Descrição", "Montante").to_string();
    let parts = [
        ("account_id", account.as_bytes()),
        ("file", file.as_bytes()),
        ("mapping", columns.as_bytes()),
    ];
    let (status, _) = running.try_post_statement(IMPORT, &parts)?;
    Some(status)
}

/// Starts the product again and returns how many movements there are, each
/// with its assignment and all of one import, or none of them.
fn movements_after_a_start(folder: &Path) -> usize {
    assert!(RunningProcess::start(folder).stop("INT").status.success());
    assert!(!folder.join(JOURNAL).exists());
    let connection = Connection::open(folder.join(STORE)).unwrap();
    let check: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(check, "ok");
    let count = |table: &str| -> usize {
        let sql = format!("SELECT count(*) FROM {table}");
        let count: u32 = connection.query_row(&sql, [], |row| row.get(0)).unwrap();
        count as usize
    };
    assert_eq!(count("accounts"), 1);
    let movements = count("transactions");
    assert_eq!(count("category_assignments"), movements);
    assert_eq!(count("imports"), usize::from(movements > 0));
    movements
}

// SP-015/TC-11: the store grows with the import, and the system ends the
// process at the first page it writes after 1 MB more.
#[test]
fn sp015_tc11_an_import_killed_in_the_middle_of_its_commit_is_not_there() {
    let folder = data_folder();
    let store = folder.path().join(STORE);
    let account = with_a_deleted_import(folder.path(), 9_000);
    let mut seen = Vec::new();
    let is_cut = (0..KILLS).any(|_| {
        let before = fs::metadata(&store).unwrap().len();
        let place = before + 1_000_000;
        let running =
            RunningProcess::spawn(command_killed_after(place, folder.path()), folder.path());
        // Undone before the end, it can still have said that it failed.
        let answer = send_import(&running, &account);
        assert!([None, Some(500)].contains(&answer), "{answer:?}");
        let output = running.output_within(LIMIT);
        assert_eq!(output.status.signal(), Some(FILE_TOO_LARGE));
        let after = fs::metadata(&store).unwrap().len();
        assert!(after <= place, "{after} bytes, to be cut at {place}");
        let is_cut = folder.path().join(JOURNAL).exists() && after > before;
        if !is_cut {
            seen.push((before, after));
            assert_eq!(movements_after_a_start(folder.path()), 0);
        }
        is_cut
    });
    assert!(
        is_cut,
        "never cut in the middle: bytes before and after {seen:?}"
    );
    assert!(found(folder.path(), "LOJA INVENTADA") > 0);

    assert_eq!(movements_after_a_start(folder.path()), 0);
    // C13: the next start leaves nothing of what was cut off.
    assert_eq!(found(folder.path(), "LOJA INVENTADA"), 0);
    let running = RunningProcess::start(folder.path());
    assert_eq!(send_import(&running, &account), Some(201));
    running.stop("INT");
    assert_eq!(movements_after_a_start(folder.path()), ROWS);
}

// SP-015/TC-11: another reader keeps the import from ending until the process
// was asked to stop. The stop gives it a limited time, so on a slow computer
// it may be cut off: then it is not there at all.
#[test]
fn sp015_tc11_an_import_in_progress_at_the_stop_is_there_whole_or_not_at_all() {
    let folder = data_folder();
    let account = with_a_deleted_import(folder.path(), 9_000);
    let running = RunningProcess::start(folder.path());
    let reader = Connection::open(folder.path().join(STORE)).unwrap();
    reader
        .execute_batch("BEGIN; SELECT count(*) FROM imports;")
        .unwrap();
    let status = std::thread::scope(|scope| {
        let sent = scope.spawn(|| send_import(&running, &account));
        // The journal is there from the first change of the import on.
        while !folder.path().join(JOURNAL).exists() {
            assert!(!sent.is_finished(), "answered without a change");
            std::thread::sleep(Duration::from_millis(1));
        }
        running.signal("INT");
        // It takes no new connection once it is stopping.
        while TcpStream::connect((Ipv4Addr::LOCALHOST, running.port)).is_ok() {
            std::thread::sleep(Duration::from_millis(1));
        }
        reader.execute_batch("COMMIT").unwrap();
        sent.join().unwrap()
    });
    drop(reader);
    assert_eq!(running.output_within(LIMIT).status.code(), Some(0));
    let movements = movements_after_a_start(folder.path());
    match status {
        Some(201) => assert_eq!(movements, ROWS),
        // Stored, and cut off before the answer.
        None => assert!([0, ROWS].contains(&movements), "{movements}"),
        Some(status) => assert_eq!((status, movements), (500, 0)),
    }
}
