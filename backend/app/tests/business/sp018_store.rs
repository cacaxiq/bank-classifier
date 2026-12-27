//! SP-018/TC-6 and TC-7 with the real process: what is deleted is in no file
//! of the data folder, not after the end of the store and not in the copy made
//! before an update.
#![cfg(unix)]

use std::fs;
use std::path::Path;

use rusqlite::Connection;
use serde_json::Value;

use crate::process::{command, data_folder, logged, output_within, RunningProcess};
use crate::sp010_contract::import_address;
use crate::sp015_store::{is_same_data, COPY, LIMIT, STORE};
use crate::sp016_private::{file, found};

const PARTIAL_COPY: &str = "bank-classifier.sqlite.before-migration.partial";

/// Every movement, and whether SQLite finds the store whole.
fn rows(folder: &Path) -> (Vec<(String, i64)>, String) {
    let connection = Connection::open(folder.join(STORE)).unwrap();
    let mut statement = connection
        .prepare("SELECT description, amount_cents FROM transactions ORDER BY id")
        .unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let check = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    (rows, check)
}

fn delete_import(process: &RunningProcess, import: &Value) -> u16 {
    let address = import_address(import["import"]["id"].as_str().unwrap());
    process.send_json("DELETE", &address, &Value::Null).0
}

fn warnings(output: &[u8]) -> Vec<Value> {
    let lines = logged(output).into_iter();
    lines.filter(|line| line["event"] == "warning").collect()
}

/// Starts the product on the folder and stops it. The warnings it gave.
fn start_and_stop(folder: &Path) -> Vec<Value> {
    let output = RunningProcess::start(folder).stop("INT");
    assert!(output.status.success());
    warnings(&output.stdout)
}

/// A stopped product where an import was deleted, and the store as it was
/// before that.
fn with_a_deletion(rows: usize) -> (tempfile::TempDir, Vec<u8>) {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    process.import(&account, &file("OUTRAFICA", 700));
    let marked = process.import(&account, &file("MARCADOR", rows));
    let before = fs::read(folder.path().join(STORE)).unwrap();
    assert_eq!(delete_import(&process, &marked), 200);
    assert!(process.stop("INT").status.success());
    (folder, before)
}

// SP-018/TC-6: as a process killed after its journal is gone leaves it.
#[test]
fn sp018_tc6_deleted_movements_after_the_end_are_gone_after_a_start() {
    for deleted in [30, 6_000] {
        let (folder, before) = with_a_deletion(deleted);
        let store = folder.path().join(STORE);
        let whole = fs::read(&store).unwrap();
        let kept = rows(folder.path());
        assert_eq!((kept.0.len(), kept.1.as_str()), (700, "ok"));
        assert_eq!(start_and_stop(folder.path()), [Value::Null; 0]);
        assert!(is_same_data(&store, &whole), "a whole store changed");

        let mut longer = whole.clone();
        longer.extend(&before[whole.len()..]);
        // Which rows were at the end depends on their random identifiers.
        longer.extend(b"MARCADOR");
        fs::write(&store, &longer).unwrap();
        assert!(found(folder.path(), "MARCADOR") > 0);
        assert_eq!(start_and_stop(folder.path()), [Value::Null; 0]);
        assert_eq!(found(folder.path(), "MARCADOR"), 0);
        assert!(is_same_data(&store, &whole));
        assert_eq!(rows(folder.path()), kept);
    }
}

// SP-018, Behavior 4: a store that says it is smaller than it is keeps every
// byte. Since SP-014 (Behavior 6) it is not opened either: it is damaged.
#[test]
fn sp018_a_store_in_doubt_is_not_cut() {
    let (folder, _) = with_a_deletion(30);
    let store = folder.path().join(STORE);
    let mut damaged = fs::read(&store).unwrap();
    let pages = u32::from_be_bytes(damaged[28..32].try_into().unwrap());
    damaged[28..32].copy_from_slice(&(pages - 1).to_be_bytes());
    fs::write(&store, &damaged).unwrap();
    let output = output_within(command(folder.path()).spawn().unwrap(), LIMIT);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(logged(&output.stdout)[0]["cause"], "store_damaged");
    assert!(fs::read(&store).unwrap() == damaged);
}

// SP-018/TC-7
#[test]
fn sp018_tc7_the_copy_made_before_an_update_goes_before_the_import() {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    let marked = process.import(&account, &file("MARCADOR", 40));
    let [store, copy, partial] = [STORE, COPY, PARTIAL_COPY].map(|name| folder.path().join(name));
    fs::copy(&store, &copy).unwrap();
    fs::copy(&store, &partial).unwrap();

    // An import that does not exist is no reason to lose the copy.
    let address = import_address("00000000-0000-4000-8000-00000000abcd");
    assert_eq!(process.send_json("DELETE", &address, &Value::Null).0, 404);
    assert!(copy.exists() && partial.exists());

    assert_eq!(delete_import(&process, &marked), 200);
    assert!(!copy.exists() && !partial.exists());
    assert_eq!(found(folder.path(), "MARCADOR"), 0);
    process.stop("INT");
    assert_eq!(found(folder.path(), "MARCADOR"), 0);
}

// SP-018/TC-7
#[test]
fn sp018_tc7_a_copy_that_cannot_be_removed_keeps_the_import() {
    for name in [COPY, PARTIAL_COPY] {
        let folder = data_folder();
        let process = RunningProcess::start(folder.path());
        let account = process.new_account("Conta");
        let marked = process.import(&account, &file("MARCADOR", 40));
        // A folder in its place, which the product does not remove. The
        // administrator, who may run this test, can remove any file.
        let copy = folder.path().join(name);
        fs::create_dir(&copy).unwrap();
        let address = import_address(marked["import"]["id"].as_str().unwrap());
        let (status, problem) = process.send_json("DELETE", &address, &Value::Null);
        assert_eq!(status, 500, "{name}");
        assert_eq!(problem["code"], "unexpected_error");
        assert!(copy.exists());
        let (_, page) = process.send_json("GET", "/api/transactions", &Value::Null);
        assert_eq!(page["total_count"], 40, "{name}");

        fs::remove_dir(&copy).unwrap();
        assert_eq!(delete_import(&process, &marked), 200);
        let output = process.stop("INT");
        let refused = logged(&output.stdout)
            .into_iter()
            .find(|line| line["status"] == 500)
            .unwrap();
        assert_eq!(refused["cause"], "store_unavailable");
    }
}
