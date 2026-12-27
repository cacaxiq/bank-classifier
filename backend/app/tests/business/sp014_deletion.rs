//! S-008/AC-5 to AC-8 and SP-014/TC-1: deleting an account and deleting
//! everything, for real, whole or not at all. Invented files, on temporary
//! folders only.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;
use bank_classifier::platform::store::Store;
use bank_classifier::testing::run_process_with;
use bank_classifier::testing::statements::Statement;
use bank_classifier_core::categorization::LoadStartingDataError;
use bank_classifier_core::datacontrol::{DeleteAllData, PurgeCategories};
use bank_classifier_core::ports::{CurrentOwner, StoreFailure};
use bank_classifier_core::shared::OwnerId;
use rusqlite::Connection;
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::process::{
    child_command, command_after, data_folder, file_size_limit, is_child, logged, RunningProcess,
};
use crate::sp001_protection::assert_problem;
use crate::sp002_store::allow_writing_before_the_commit;
use crate::sp003_import::{body, Importing, IMPORT, PREVIEW};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::{category_of, RULES};
use crate::sp010_contract::NOBODY;
use crate::sp014_contract::{account_address, ACCOUNTS, DELETION, STORAGE};
use crate::sp015_store::{is_same_data, COPY, JOURNAL, LIMIT, STORE};
use crate::sp016_private::{file, found};
use crate::sp020_contract::CATEGORIES;

const PARTIAL_COPY: &str = "bank-classifier.sqlite.before-migration.partial";
/// In every text that must go.
const MARKER: &str = "MARCADOR";
/// In cents; four bytes that nothing else has.
const MARKED_AMOUNT: i64 = 1_234_567_891;

/// Marker texts, in any case, and the marked amount as SQLite keeps it.
fn traces(folder: &Path) -> usize {
    let amount = i32::try_from(MARKED_AMOUNT).unwrap();
    let amounts: usize = [amount.to_be_bytes(), (-amount).to_be_bytes()]
        .iter()
        .map(|bytes| {
            fs::read_dir(folder)
                .unwrap()
                .map(|entry| {
                    let content = fs::read(entry.unwrap().path()).unwrap();
                    content.windows(4).filter(|part| part == bytes).count()
                })
                .sum::<usize>()
        })
        .sum();
    found(folder, MARKER) + found(folder, "segredo-do-nome.csv") + amounts
}

/// One movement, of the marked amount.
fn marked_file() -> Vec<u8> {
    Statement::checking()
        .movement("07-07-2026", "COMPRA MARCADOR VALOR", -MARKED_AMOUNT)
        .exported()
}

fn delete_everything(process: &RunningProcess) -> u16 {
    let mut stream = send_confirmed(process, &format!("POST {DELETION}")).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    let status = head[9..12].parse().unwrap();
    assert!(status != 204 || body.is_empty());
    status
}

fn delete_account(process: &RunningProcess, account: &str) -> (u16, Value) {
    process.send_json("DELETE", &account_address(account), &Value::Null)
}

/// Everything a store tells, without what is drawn at each start: identifiers
/// and instants.
fn content(folder: &Path) -> Vec<String> {
    let connection = Connection::open(folder.join(STORE)).unwrap();
    [
        "SELECT name || '|' || normalized_name || '|' || kind || '|' || fixed_commitment || '|' ||
             is_system || '|' || owner_id FROM categories ORDER BY name",
        "SELECT sequence || '|' || text || '|' || normalized_text || '|' || direction || '|' ||
             origin || '|' || name || '|' || rules.owner_id
         FROM rules JOIN categories ON categories.id = category_id ORDER BY sequence",
        "SELECT 'account ' || id FROM accounts",
        "SELECT 'mapping ' || account_id FROM column_mappings",
        "SELECT 'import ' || id FROM imports",
        "SELECT 'transaction ' || id FROM transactions",
        "SELECT 'assignment ' || transaction_id FROM category_assignments",
        "SELECT 'migration ' || version FROM applied_migrations",
        "SELECT 'schema ' || name || sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name",
        "SELECT 'version ' || user_version FROM pragma_user_version",
        "SELECT 'free ' || freelist_count FROM pragma_freelist_count",
        "SELECT 'check ' || quick_check FROM pragma_quick_check",
    ]
    .into_iter()
    .flat_map(|sql| {
        let mut statement = connection.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.collect::<Result<Vec<String>, _>>().unwrap()
    })
    .collect()
}

/// What a first start leaves.
fn as_new() -> Vec<String> {
    let folder = data_folder();
    RunningProcess::start(folder.path()).stop("INT");
    content(folder.path())
}

/// A product used for a while, with the marker in every text she can give: two
/// accounts, imports, a correction, a category, a rule of her own and a
/// starting one changed.
fn use_it(folder: &Path, rows: usize) -> RunningProcess {
    let process = RunningProcess::start(folder);
    let accounts = ["Conta MARCADOR", "Outra MARCADOR"].map(|name| process.new_account(name));
    process.import(&accounts[0], &marked_file());
    process.import(&accounts[0], &file(MARKER, rows));
    process.import(&accounts[1], &file("MARCADOR DOIS", rows / 3 + 1));

    let category = json!({ "name": "Categoria MARCADOR", "kind": "spending" });
    let (status, category) = process.send_json("POST", CATEGORIES, &category);
    assert_eq!(status, 201);
    let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
    let address = category_of(page["items"][0]["id"].as_str().unwrap());
    let input = json!({ "category_id": category["id"] });
    assert_eq!(process.send_json("PUT", &address, &input).0, 200);
    let rule = json!({
        "text": "MARCADOR DOIS", "direction": "both", "category_id": category["id"]
    });
    assert_eq!(process.send_json("POST", RULES, &rule).0, 201);
    let (_, rules) = process.send_json("GET", RULES, &Value::Null);
    let first = rules["items"][0]["id"].as_str().unwrap();
    let change = json!({ "text": "MUDADA MARCADOR", "category_id": category["id"] });
    let address = format!("{RULES}/{first}");
    assert_eq!(process.send_json("PATCH", &address, &change).0, 200);
    process
}

fn log_line(output: &[u8], event: &str) -> Value {
    let mut lines: Vec<_> = logged(output)
        .into_iter()
        .filter(|line| line["event"] == event)
        .collect();
    assert_eq!(lines.len(), 1, "{event}");
    assert!(lines[0]["duration_ms"].is_u64());
    lines[0].as_object_mut().unwrap().remove("duration_ms");
    lines.remove(0)
}

// S-008/AC-5 and AC-6
#[test]
fn s008_ac5_ac6_after_everything_is_deleted_it_is_a_first_start_without_a_trace() {
    let new = as_new();
    for rows in [3, 90, 2_500] {
        let folder = data_folder();
        let process = use_it(folder.path(), rows);
        let store = folder.path().join(STORE);
        for name in [COPY, PARTIAL_COPY] {
            fs::copy(&store, folder.path().join(name)).unwrap();
        }
        assert!(traces(folder.path()) > 3 * rows);
        let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
        let count = page["total_count"].clone();

        assert_eq!(delete_everything(&process), 204);
        assert_eq!(traces(folder.path()), 0, "{rows} rows");
        for name in [COPY, PARTIAL_COPY, JOURNAL] {
            assert!(!folder.path().join(name).exists(), "{name}");
        }
        assert_eq!(
            process.send_json("GET", ACCOUNTS, &Value::Null).1,
            json!([])
        );
        for list in [TRANSACTIONS, IMPORT] {
            let (_, page) = process.send_json("GET", list, &Value::Null);
            assert_eq!(page["total_count"], 0, "{list}");
        }
        let (_, summary) = process.send_json("GET", SUMMARY, &Value::Null);
        assert_eq!(summary["spending_cents"], 0);
        // It goes on being used without a new start.
        let account = process.new_account("Conta nova");
        process.import(&account, &file("DEPOIS", 5));
        assert_eq!(delete_everything(&process), 204, "and again");

        let output = process.stop("INT");
        assert!(output.stderr.is_empty());
        let written = String::from_utf8(output.stdout.clone()).unwrap();
        let written = written.to_lowercase();
        for secret in ["marcador", "segredo", "categoria", "1234567891", "nova"] {
            assert!(!written.contains(secret), "{secret:?} was written");
        }
        let first_only = written.lines().filter(|line| line.contains("all_data"));
        let first = first_only.map(str::to_string).next().unwrap() + "\n";
        assert_eq!(
            log_line(first.as_bytes(), "all_data_deleted"),
            json!({ "event": "all_data_deleted", "removed_count": count })
        );
        assert_eq!(traces(folder.path()), 0, "after the stop");
        assert_eq!(content(folder.path()), new);
        assert!(RunningProcess::start(folder.path())
            .stop("INT")
            .status
            .success());
        assert_eq!(content(folder.path()), new, "after another start");
    }
}

// S-008/AC-5: only the deletion of all data brings the starting list of the
// installed version. The store is of a version whose list was another.
#[test]
fn s008_ac5_a_newer_starting_list_comes_only_with_the_deletion() {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    process.import(&account, &file("LIDL", 30));
    process.stop("INT");
    Connection::open(folder.path().join(STORE))
        .unwrap()
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             UPDATE rules SET text = 'LISTA ANTIGA', normalized_text = 'lista antiga'
             WHERE sequence = 5;
             DELETE FROM rules WHERE sequence = 7;
             DELETE FROM categories WHERE id = (
                 SELECT id FROM categories
                 WHERE id NOT IN (SELECT category_id FROM rules)
                     AND id NOT IN (SELECT category_id FROM category_assignments)
                     AND kind <> 'uncategorized'
                 LIMIT 1);
             UPDATE categories SET name = 'Nome antigo', normalized_name = 'nome antigo'
             WHERE id = (SELECT category_id FROM rules WHERE sequence = 9);",
        )
        .unwrap();
    let older = content(folder.path());
    assert_ne!(older, as_new());
    let assignments = || -> Vec<(String, String, String)> {
        Connection::open(folder.path().join(STORE))
            .unwrap()
            .prepare("SELECT transaction_id, category_id, source FROM category_assignments")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let assigned = assignments();
    assert_eq!(assigned.len(), 30);
    for _ in 0..2 {
        RunningProcess::start(folder.path()).stop("INT");
        assert_eq!(content(folder.path()), older, "a start changed something");
        assert_eq!(assignments(), assigned);
    }
    let process = RunningProcess::start(folder.path());
    assert_eq!(delete_everything(&process), 204);
    process.stop("INT");
    assert_eq!(content(folder.path()), as_new());
}

// S-008/AC-7
#[test]
fn s008_ac7_the_folder_is_told_and_who_can_read_it() {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    for (mode, is_open) in [(0o700, false), (0o740, true), (0o702, true), (0o711, false)] {
        fs::set_permissions(folder.path(), Permissions::from_mode(mode)).unwrap();
        assert_eq!(
            process.send_json("GET", STORAGE, &Value::Null),
            (
                200,
                json!({ "location": folder.path(), "folder_readable_by_others": is_open })
            ),
            "{mode:o}"
        );
    }
    let output = process.stop("INT");
    let written = String::from_utf8(output.stdout).unwrap();
    assert!(!written.contains(folder.path().to_str().unwrap()));
}

// S-008/AC-8
#[tokio::test]
async fn s008_ac8_an_account_goes_with_what_is_in_it_and_nothing_else() {
    let mut app = Importing::start().await;
    app.import_as_proposed(file("PRIMEIRA", 40)).await;
    app.import_as_proposed(file("PRIMEIRA B", 5)).await;
    let first = app.account.clone();
    let second = new_account(&app.running, "Segunda").await;
    app.account = second.clone();
    app.import_as_proposed(file("SEGUNDA", 7)).await;
    let categories = body(&app.running.get("/api/rules?limit=200").await);

    let address = account_address(&first);
    // Another owner has one: it is as if it did not exist.
    app.store()
        .execute_batch(&format!(
            "INSERT INTO accounts VALUES ('{NOBODY}', 'another', 'Dela', 'dela', 'checking', 'x')"
        ))
        .unwrap();
    for unknown in [NOBODY, "x", "%FF", "' OR 1=1 --"] {
        let encoded = unknown.replace(' ', "%20").replace('\'', "%27");
        let answer = app.running.delete(&account_address(&encoded)).await;
        assert_problem(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    assert_eq!(app.count("accounts"), 3);

    let answer = app.running.delete(&address).await;
    answer.assert_status_ok();
    assert_eq!(body(&answer), json!({ "removed_transactions": 45 }));
    let again = app.running.delete(&address).await;
    assert_problem(&again, StatusCode::NOT_FOUND, "not_found");

    let accounts = body(&app.running.get(ACCOUNTS).await);
    assert_eq!(accounts.as_array().unwrap().len(), 1);
    assert_eq!(accounts[0]["id"], second);
    assert_eq!(accounts[0]["transaction_count"], 7);
    assert_eq!(accounts[0]["has_mapping"], true);
    for (table, count) in [
        ("accounts", 2),
        ("column_mappings", 1),
        ("imports", 1),
        ("transactions", 7),
        ("category_assignments", 7),
    ] {
        assert_eq!(app.count(table), count, "{table}");
    }
    let after = body(&app.running.get("/api/rules?limit=200").await);
    assert_eq!(after["total_count"], categories["total_count"]);

    // A statement chosen before it was deleted has nowhere to go.
    app.account = first;
    for route in [PREVIEW, IMPORT] {
        let answer = app.send(route, file("TARDE", 3), None).await;
        assert!(answer.status_code().is_client_error(), "{route}");
    }
    assert_eq!(app.count("transactions"), 7);
    // The name is free, and the new account remembers nothing.
    let renewed = new_account(&app.running, "Conta à ordem").await;
    let accounts = body(&app.running.get(ACCOUNTS).await);
    let mut accounts = accounts.as_array().unwrap().iter();
    let renewed = accounts.find(|one| one["id"] == *renewed).unwrap();
    assert_eq!(renewed["has_mapping"], false);
    assert_eq!(renewed["transaction_count"], 0);

    // One without a movement.
    let empty = account_address(renewed["id"].as_str().unwrap());
    let answer = app.running.delete(&empty).await;
    assert_eq!(body(&answer), json!({ "removed_transactions": 0 }));
}

// SP-014/TC-1: beside others, small and of many pages.
#[test]
fn sp014_tc1_nothing_of_a_deleted_account_is_left_in_any_file() {
    for (before, deleted, after) in [(0, 1, 0), (3, 40, 3), (700, 1_500, 700), (900, 30, 900)] {
        let folder = data_folder();
        let process = RunningProcess::start(folder.path());
        let kept = process.new_account("Conta que fica");
        let account = process.new_account("Conta MARCADOR");
        if before > 0 {
            process.import(&kept, &file("ANTESFICA", before));
        }
        process.import(&account, &marked_file());
        process.import(&account, &file(MARKER, deleted));
        if after > 0 {
            process.import(&kept, &file("DEPOISFICA", after));
        }
        let store = folder.path().join(STORE);
        for name in [COPY, PARTIAL_COPY] {
            fs::copy(&store, folder.path().join(name)).unwrap();
        }
        // Not lost for an account that does not exist.
        assert_eq!(delete_account(&process, NOBODY).0, 404);
        assert!(folder.path().join(COPY).exists());
        assert!(traces(folder.path()) > 0);
        let names = found(folder.path(), "segredo-do-nome.csv");

        let (status, removed) = delete_account(&process, &account);
        assert_eq!(
            (status, removed),
            (200, json!({ "removed_transactions": deleted + 1 }))
        );
        let left = |when: &str| {
            let imports = usize::from(before > 0) + usize::from(after > 0);
            assert!(names > imports);
            assert_eq!(traces(folder.path()), imports, "{when}, {deleted} rows");
            assert_eq!(found(folder.path(), &account), 0, "{when}, {deleted} rows");
            assert!(!folder.path().join(COPY).exists());
            assert!(!folder.path().join(PARTIAL_COPY).exists());
        };
        left("at once");
        let output = process.stop("INT");
        left("after the stop");
        assert!(output.stderr.is_empty());
        let written = String::from_utf8(output.stdout.clone()).unwrap();
        assert!(!written.to_lowercase().contains("marcador"));
        assert_eq!(
            log_line(&output.stdout, "account_deleted"),
            json!({
                "event": "account_deleted", "account_id": account, "removed_count": deleted + 1
            })
        );
    }
}

// SP-014, Behavior 2 and 3: the copy goes first, and what cannot lose it stays.
#[test]
fn sp014_a_copy_that_cannot_be_removed_keeps_everything() {
    let folder = data_folder();
    let process = use_it(folder.path(), 20);
    let before = fs::read(folder.path().join(STORE)).unwrap();
    let (_, accounts) = process.send_json("GET", ACCOUNTS, &Value::Null);
    let account = accounts[0]["id"].as_str().unwrap();
    for name in [COPY, PARTIAL_COPY] {
        // A folder in its place: the administrator can remove any file.
        fs::create_dir(folder.path().join(name)).unwrap();
        assert_eq!(delete_everything(&process), 500, "{name}");
        assert_eq!(delete_account(&process, account).0, 500, "{name}");
        assert!(fs::read(folder.path().join(STORE)).unwrap() == before);
        fs::remove_dir(folder.path().join(name)).unwrap();
    }
    assert_eq!(delete_everything(&process), 204);
}

// All or nothing when the disk is full: the journal does not fit.
#[test]
fn sp014_a_full_disk_deletes_nothing() {
    let folder = data_folder();
    use_it(folder.path(), 4_000).stop("INT");
    let before = fs::read(folder.path().join(STORE)).unwrap();
    let mut limited = command_after(
        &format!("{}; trap '' XFSZ", file_size_limit(256 * 1024)),
        folder.path(),
    );
    limited.env("LLVM_PROFILE_FILE", "/dev/null");
    let process = RunningProcess::spawn(limited, folder.path());
    assert_eq!(delete_everything(&process), 500);
    let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
    assert!(page["total_count"].as_u64().unwrap() > 4_000);
    process.stop("INT");
    assert!(is_same_data(&folder.path().join(STORE), &before));
    let process = RunningProcess::start(folder.path());
    assert_eq!(delete_everything(&process), 204);
    assert_eq!(traces(folder.path()), 0);
}

const HALF_WRITTEN: &str = "half-written";
const COMMITTED: &str = "committed";

/// Not a test by itself: the process of the next two, with routes that delete
/// everything and stop on the way.
#[test]
fn stopped_deletion_child() {
    struct Owner;
    impl CurrentOwner for Owner {
        fn current_owner(&self) -> OwnerId {
            OwnerId::new("00000000-0000-4000-8000-000000000001")
        }
    }
    /// The categories and the rules stay: that part is not public.
    struct Nothing;
    impl PurgeCategories for Nothing {
        fn purge_and_start_again(&self, _: &OwnerId) -> Result<(), LoadStartingDataError> {
            Ok(())
        }
    }
    fn stop_here(name: &str) -> ! {
        let folder = std::env::var_os("BANK_CLASSIFIER_DATA_DIR").unwrap();
        fs::write(Path::new(&folder).join(name), "").unwrap();
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
    fn delete(store: &Store, stops_half_way: bool) {
        let deleted: Result<(), StoreFailure> = store.unit_of_work(|unit| {
            if stops_half_way {
                allow_writing_before_the_commit(unit);
            }
            unit.ask_to_rewrite()?;
            let deletion = DeleteAllData {
                accounts: unit,
                categories: &Nothing,
                current_owner: &Owner,
            };
            assert!(deletion.run().unwrap() > 0);
            if stops_half_way {
                unit.connection().cache_flush().unwrap();
                stop_here(HALF_WRITTEN);
            }
            Ok(())
        });
        deleted.unwrap();
        stop_here(COMMITTED);
    }
    if !is_child() {
        return;
    }
    let _ = run_process_with(|store| {
        let route = |stops_half_way| {
            let store = store.clone();
            get(move || async move {
                let work = tokio::task::spawn_blocking(move || delete(&store, stops_half_way));
                work.await.unwrap();
            })
        };
        Router::new()
            .route("/api/half-written", route(true))
            .route("/api/committed", route(false))
    });
}

/// A store with `rows` movements, where a deletion of everything was killed
/// when it reached `point`. And the store as it was.
fn killed_at(point: &str, rows: usize) -> (TempDir, Vec<u8>) {
    let folder = data_folder();
    use_it(folder.path(), rows).stop("INT");
    let before = fs::read(folder.path().join(STORE)).unwrap();
    let running = RunningProcess::spawn(
        child_command("sp014_deletion::stopped_deletion_child", folder.path()),
        folder.path(),
    );
    let mut stream = running.connect();
    write!(
        stream,
        "GET /api/{point} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\r\n",
        running.port,
        running.token()
    )
    .unwrap();
    let limit = Instant::now() + LIMIT;
    while !folder.path().join(point).exists() {
        assert!(Instant::now() < limit, "it did not get there");
        std::thread::sleep(Duration::from_millis(10));
    }
    running.signal("KILL");
    running.output_within(LIMIT);
    fs::remove_file(folder.path().join(point)).unwrap();
    (folder, before)
}

#[test]
fn sp014_a_deletion_killed_in_the_middle_of_its_commit_is_undone_whole() {
    let (folder, before) = killed_at(HALF_WRITTEN, 1_500);
    let store = folder.path().join(STORE);
    assert!(folder.path().join(JOURNAL).exists());
    assert!(fs::read(&store).unwrap() != before, "half written");
    let process = RunningProcess::start(folder.path());
    let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
    assert_eq!(page["total_count"], 1_500 + 501 + 1);
    assert!(is_same_data(&store, &before), "as it was");
    assert_eq!(delete_everything(&process), 204);
    process.stop("INT");
    assert_eq!(traces(folder.path()), 0);
    assert_eq!(content(folder.path()), as_new());
}

// Killed after the deletion is kept and before the store is rewritten: nothing
// is left, and the next start does what was missing.
#[test]
fn sp014_a_deletion_killed_before_the_store_is_rewritten_is_ended_by_the_next_start() {
    let (folder, _) = killed_at(COMMITTED, 1_500);
    let number = |sql: &str| -> i64 {
        let connection = Connection::open(folder.path().join(STORE)).unwrap();
        connection.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(number("SELECT count(*) FROM transactions"), 0);
    assert_eq!(number("PRAGMA user_version"), 1);
    RunningProcess::start(folder.path()).stop("INT");
    assert_eq!(number("PRAGMA user_version"), 0);
    // The category and the rules with the marker are what the child leaves.
    assert_eq!(found(folder.path(), "COMPRA 0"), 0);
    assert_eq!(found(folder.path(), "Conta MARCADOR"), 0);
    assert_eq!(found(folder.path(), "segredo-do-nome.csv"), 0);
}

/// Sends the request, `POST /…` or `DELETE /…`, and does not wait. Nothing when
/// the process ended.
pub fn send_confirmed(process: &RunningProcess, request: &str) -> Option<TcpStream> {
    let mut stream = process.try_connect()?;
    write!(
        stream,
        "{request} HTTP/1.1\r\nHost: 127.0.0.1:{0}\r\nOrigin: http://127.0.0.1:{0}\r\n\
         Authorization: Bearer {1}\r\nContent-Type: application/json\r\n\
         Content-Length: 18\r\nConnection: close\r\n\r\n{{\"confirmed\":true}}",
        process.port,
        process.token()
    )
    .ok()?;
    Some(stream)
}

/// How long it takes on a copy of the store of `used`.
fn time_of(request: &str, used: &Path) -> Duration {
    let folder = data_folder();
    fs::copy(used.join(STORE), folder.path().join(STORE)).unwrap();
    let process = RunningProcess::start(folder.path());
    let started = Instant::now();
    let mut answer = String::new();
    let mut stream = send_confirmed(&process, request).unwrap();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 20"));
    started.elapsed()
}

/// Somebody who reads the store: until this goes, nobody writes in the file.
fn reading(folder: &Path) -> Connection {
    let reader = Connection::open(folder.join(STORE)).unwrap();
    reader
        .execute_batch("BEGIN; SELECT count(*) FROM imports;")
        .unwrap();
    reader
}

fn wait_for_the_journal(folder: &Path) {
    let limit = Instant::now() + LIMIT;
    while !folder.join(JOURNAL).exists() {
        assert!(Instant::now() < limit, "the deletion never began");
        std::thread::sleep(Duration::from_millis(1));
    }
}

// "Delete everything" and the deletion of an account, killed at any moment: the
// next start finds all of it or nothing, and in the second case no trace.
#[test]
fn sp014_a_deletion_killed_at_any_moment_is_whole_or_was_not_made() {
    const ROWS: usize = 3_000;
    let new = as_new();
    let used = data_folder();
    use_it(used.path(), ROWS).stop("INT");
    let all = content(used.path());
    let account: String = Connection::open(used.path().join(STORE))
        .unwrap()
        .query_row(
            "SELECT id FROM accounts WHERE name = 'Conta MARCADOR'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let without_the_account = {
        let folder = data_folder();
        fs::copy(used.path().join(STORE), folder.path().join(STORE)).unwrap();
        let process = RunningProcess::start(folder.path());
        assert_eq!(delete_account(&process, &account).0, 200);
        process.stop("INT");
        content(folder.path())
    };
    for (request, after) in [
        (format!("POST {DELETION}"), &new),
        (
            format!("DELETE {}", account_address(&account)),
            &without_the_account,
        ),
    ] {
        // From the first moment to past the end, whatever the computer takes.
        let step = time_of(&request, used.path()) / 20;
        let (mut kept, mut gone) = (0, 0);
        let mut delay = Duration::ZERO;
        let mut waits = true;
        while gone < 3 {
            assert!(kept + gone < 200, "it never ended");
            let folder = data_folder();
            fs::copy(used.path().join(STORE), folder.path().join(STORE)).unwrap();
            let mut process = RunningProcess::start(folder.path());
            // The first one is killed for certain before its end, however quick
            // the computer: somebody is reading the store, so it has made its
            // changes, as the journal shows, and cannot write them.
            let reader = waits.then(|| reading(folder.path()));
            let _stream = send_confirmed(&process, &request);
            if waits {
                wait_for_the_journal(folder.path());
            } else {
                std::thread::sleep(delay);
            }
            process.kill();
            process.output_within(LIMIT);
            drop(reader);

            let next = RunningProcess::start(folder.path());
            next.stop("INT");
            let found = content(folder.path());
            if found == *after {
                gone += 1;
                assert!(*after != new || traces(folder.path()) == 0, "{delay:?}");
            } else {
                assert!(found == all, "neither one nor the other: {delay:?}");
                kept += 1;
                // Killed before the store is touched, the journal stays, with
                // what the store still has. The next deletion takes both.
                let again = RunningProcess::start(folder.path());
                assert_eq!(delete_everything(&again), 204);
                again.stop("INT");
                assert_eq!(traces(folder.path()), 0, "{delay:?}");
                assert!(!folder.path().join(JOURNAL).exists());
            }
            if waits {
                assert_eq!((kept, gone), (1, 0), "killed while it waited to write");
                waits = false;
            } else {
                delay += step;
            }
        }
        assert!(kept > 0, "never killed before the end");
        println!("{request:.20}: killed {kept} times before it was kept, {gone} after");
    }
}

/// Measured and printed, not a gate.
/// `cargo test --release --test business sp014_deletion_times -- --nocapture`
#[test]
fn sp014_deletion_times() {
    let folder = data_folder();
    let process = use_it(folder.path(), 15_000);
    let started = Instant::now();
    assert_eq!(delete_everything(&process), 204);
    println!("20000 movements deleted in {:?}", started.elapsed());
}
