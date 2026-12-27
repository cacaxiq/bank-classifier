//! SP-002/TC-1, TC-2 and TC-7, the store part: the file, its migrations, the
//! copy before them, what survives a cut and what the schema refuses.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use axum::routing::get;
use axum::Router;
use bank_classifier::platform::store::{Store, UnitOfWork};
use bank_classifier::testing::{run_process_with, start_in, TestApp};
use bank_classifier_core::ports::StoreFailure;
use rusqlite::Connection;
use tempfile::TempDir;

use crate::process::{
    child_command, command, data_folder, is_child, logged, output_within, RunningProcess,
};
use crate::sp015_store::is_same_data;

const STORE: &str = "bank-classifier.sqlite";
const COPY: &str = "bank-classifier.sqlite.before-migration";
const JOURNAL: &str = "bank-classifier.sqlite-journal";
const LIMIT: Duration = Duration::from_secs(20);

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn count(store: &Path, sql: &str) -> i64 {
    Connection::open(store)
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

/// A store made before this product had migrations, holding `sql`.
fn older_store(folder: &Path, sql: &str) -> Vec<u8> {
    let store = folder.join(STORE);
    Connection::open(&store)
        .unwrap()
        .execute_batch(sql)
        .unwrap();
    fs::read(store).unwrap()
}

// SP-002/TC-1 (store part)
#[test]
fn sp002_tc1_a_fresh_folder_gets_a_private_store_with_the_migration_recorded() {
    let folder = data_folder();
    let store = folder.path().join(STORE);
    let running = RunningProcess::start(folder.path());
    assert_eq!(mode(&store), 0o600);
    assert!(!folder.path().join(COPY).exists(), "nothing to copy");
    assert!(running.stop("INT").status.success());
    assert_eq!(
        count(
            &store,
            "SELECT version FROM applied_migrations WHERE applied_at LIKE '____-__-__T__:__:__Z'"
        ),
        1
    );

    // A second start finds nothing pending.
    RunningProcess::start(folder.path());
    assert_eq!(count(&store, "SELECT count(*) FROM applied_migrations"), 1);
    assert!(!folder.path().join(COPY).exists());
}

// SP-002/TC-2
#[test]
fn sp002_tc2_an_existing_store_is_copied_before_a_pending_migration() {
    let folder = data_folder();
    let before = older_store(folder.path(), "CREATE TABLE older (kept TEXT);");
    fs::write(folder.path().join(COPY), "an older copy").unwrap();
    fs::set_permissions(folder.path().join(COPY), fs::Permissions::from_mode(0o644)).unwrap();

    RunningProcess::start(folder.path());
    assert_eq!(fs::read(folder.path().join(COPY)).unwrap(), before);
    assert_eq!(mode(&folder.path().join(COPY)), 0o600);
    let store = folder.path().join(STORE);
    assert_eq!(count(&store, "SELECT count(*) FROM older"), 0, "kept");
    assert_eq!(count(&store, "SELECT version FROM applied_migrations"), 1);
}

// SP-002/TC-2, TC-7
#[test]
fn sp002_tc2_a_migration_that_fails_stops_the_start_and_changes_nothing() {
    let folder = data_folder();
    // `categories` is in the way of migration 1, after other tables are made.
    let before = older_store(folder.path(), "CREATE TABLE categories (mine TEXT);");
    for _ in 0..2 {
        let output = output_within(command(folder.path()).spawn().unwrap(), LIMIT);
        assert!(!output.status.success());
        assert!(output.stderr.is_empty());
        // The second time shows that the lock was released.
        assert_eq!(
            logged(&output.stdout),
            [serde_json::json!({
                "event": "start_refused", "cause": "migration_failed", "migration": 1,
                "failure": "store_failed"
            })]
        );
        assert_eq!(fs::read(folder.path().join(STORE)).unwrap(), before);
        assert_eq!(fs::read(folder.path().join(COPY)).unwrap(), before);
        for name in ["session.address", "session.token", JOURNAL] {
            assert!(!folder.path().join(name).exists(), "{name}");
        }
    }
}

// SP-002, Behavior 2: a file that is no store is refused, not replaced.
#[test]
fn sp002_a_file_that_is_not_a_store_stops_the_start() {
    let folder = data_folder();
    let content = "not a store ".repeat(1000);
    fs::write(folder.path().join(STORE), &content).unwrap();
    let output = output_within(command(folder.path()).spawn().unwrap(), LIMIT);
    assert!(!output.status.success());
    assert_eq!(logged(&output.stdout)[0]["cause"], "store_unavailable");
    assert_eq!(
        fs::read_to_string(folder.path().join(STORE)).unwrap(),
        content
    );
}

// SP-002/TC-7
#[test]
fn sp002_tc7_a_start_on_a_taken_port_does_not_touch_the_store() {
    let folder = data_folder();
    let before = older_store(folder.path(), "CREATE TABLE older (kept TEXT);");
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut refused = command(folder.path());
    refused.env(
        "BANK_CLASSIFIER_PORT",
        taken.local_addr().unwrap().port().to_string(),
    );
    let output = output_within(refused.spawn().unwrap(), LIMIT);
    assert_eq!(logged(&output.stdout)[0]["cause"], "port_unavailable");
    assert_eq!(fs::read(folder.path().join(STORE)).unwrap(), before);
    assert!(!folder.path().join(COPY).exists());
}

/// Before the first change of a unit of work: lets `cache_flush` write to the
/// store file before the commit, as a commit cut half-way does. The product
/// never does it, and SQLite ignores the setting inside a transaction.
pub fn allow_writing_before_the_commit(unit: &UnitOfWork<'_>) {
    unit.connection()
        // Every commit of the product changes the first page, which tells which
        // store a journal is of (SP-014).
        .execute_batch("COMMIT; PRAGMA cache_spill = ON; BEGIN; PRAGMA user_version = 0;")
        .unwrap();
}

/// Not a test by itself: the process the next test starts, with a route whose
/// unit of work writes to the disk and never ends.
#[test]
fn unfinished_work_child() {
    if !is_child() {
        return;
    }
    fn unfinished(store: &Store) -> Result<(), StoreFailure> {
        store.unit_of_work(|unit| {
            allow_writing_before_the_commit(unit);
            unit.connection()
                .execute_batch(
                    "INSERT INTO accounts VALUES
                         ('unfinished', 'o', 'Unfinished', 'unfinished', 'checking', 'now');",
                )
                .unwrap();
            unit.connection().cache_flush().unwrap();
            loop {
                std::thread::sleep(Duration::from_secs(60));
            }
        })
    }
    let _ = run_process_with(|store| {
        let store = store.clone();
        Router::new().route(
            "/api/unfinished",
            get(|| async {
                let work = tokio::task::spawn_blocking(move || unfinished(&store));
                work.await.unwrap().unwrap();
            }),
        )
    });
}

// SP-002, Behavior 1b
#[test]
fn sp002_work_cut_off_by_the_end_of_the_process_is_undone_at_the_next_start() {
    for signals in [&["KILL"][..], &["INT", "INT"]] {
        let folder = data_folder();
        let store = folder.path().join(STORE);
        let running = RunningProcess::spawn(
            child_command("sp002_store::unfinished_work_child", folder.path()),
            folder.path(),
        );
        let before = fs::read(&store).unwrap();
        let mut stream = running.connect();
        write!(
            stream,
            "GET /api/unfinished HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n\r\n",
            running.port,
            running.token()
        )
        .unwrap();
        let limit = Instant::now() + LIMIT;
        while fs::read(&store).unwrap() == before {
            assert!(Instant::now() < limit, "nothing was written");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(mode(&folder.path().join(JOURNAL)), 0o600);
        for signal in signals {
            running.signal(signal);
            std::thread::sleep(Duration::from_millis(200));
        }
        running.output_within(LIMIT);
        assert!(folder.path().join(JOURNAL).exists(), "cut in the middle");

        assert!(RunningProcess::start(folder.path())
            .stop("INT")
            .status
            .success());
        assert!(is_same_data(&store, &before));
        assert!(!folder.path().join(JOURNAL).exists());
    }
}

/// The schema as the product creates it, reached by plain SQL.
struct Schema {
    connection: Connection,
    _app: TestApp,
    _folder: TempDir,
}

impl Schema {
    /// With one account, import, transaction, category, rule and assignment
    /// of the owner `o`.
    fn with_one_of_each() -> Self {
        let folder = data_folder();
        let app = start_in(folder.path());
        let connection = Connection::open(folder.path().join(STORE)).unwrap();
        connection
            .execute_batch(
                "PRAGMA foreign_keys = ON;
                 INSERT INTO accounts VALUES ('a', 'o', 'Conta', 'conta', 'checking', 'now');
                 INSERT INTO column_mappings VALUES
                     ('a', 1, 'Data', 'Descrição', 'signed', 'Montante', NULL, NULL, 0, 'now');
                 INSERT INTO imports VALUES ('i', 'o', 'a', 'synthetic.csv', 'now', 1, 0, 0);
                 INSERT INTO transactions VALUES
                     ('t', 'o', 'a', 'i', 1, '2026-02-28', 'LOJA', 'loja', -1050);
                 INSERT INTO categories VALUES ('c', 'o', 'Compras', 'compras', 'spending', 0, 0);
                 INSERT INTO categories VALUES
                     ('u', 'o', 'Por categorizar', 'por categorizar', 'uncategorized', 0, 1);
                 INSERT INTO rules VALUES
                     ('r', 'o', 'LOJA', 'loja', 'both', 'c', 'own', 1, 'now');
                 INSERT INTO category_assignments VALUES ('t', 'c', 'rule', 'r');",
            )
            .unwrap();
        Schema {
            connection,
            _app: app,
            _folder: folder,
        }
    }

    fn accepts(&self, sql: &str) {
        self.connection.execute(sql, []).expect(sql);
    }

    fn refuses(&self, sql: &str) {
        let error = self.connection.execute(sql, []).expect_err(sql);
        assert_eq!(
            error.sqlite_error_code(),
            Some(rusqlite::ErrorCode::ConstraintViolation),
            "{sql}: {error}"
        );
    }

    fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        self.connection
            .query_row(&sql, [], |row| row.get(0))
            .unwrap()
    }
}

// SP-002, Behavior 3
#[test]
fn sp002_schema_names_are_unique_for_the_owner() {
    let schema = Schema::with_one_of_each();
    schema.refuses("INSERT INTO accounts VALUES ('x', 'o', 'CONTA', 'conta', 'checking', 'now')");
    schema.accepts("INSERT INTO accounts VALUES ('x', 'p', 'CONTA', 'conta', 'checking', 'now')");
    schema
        .refuses("INSERT INTO categories VALUES ('x', 'o', 'COMPRAS', 'compras', 'income', 0, 0)");
    schema
        .accepts("INSERT INTO categories VALUES ('x', 'p', 'COMPRAS', 'compras', 'income', 0, 0)");
}

// SP-002, Behavior 3
#[test]
fn sp002_schema_one_uncategorized_category_and_fixed_commitment_only_on_spending() {
    let schema = Schema::with_one_of_each();
    schema.refuses("INSERT INTO categories VALUES ('x', 'o', 'X', 'x', 'uncategorized', 0, 1)");
    schema.accepts("INSERT INTO categories VALUES ('x', 'p', 'X', 'x', 'uncategorized', 0, 1)");
    schema.refuses("UPDATE categories SET kind = 'uncategorized', is_system = 1 WHERE id = 'c'");
    // The one system category is the uncategorized one, both ways.
    schema.refuses("UPDATE categories SET is_system = 1 WHERE id = 'c'");
    schema.refuses("UPDATE categories SET kind = 'income' WHERE id = 'u'");

    schema.accepts("UPDATE categories SET fixed_commitment = 1 WHERE id = 'c'");
    schema.refuses("UPDATE categories SET kind = 'income' WHERE id = 'c'");
    schema.refuses("UPDATE categories SET fixed_commitment = 1 WHERE id = 'u'");
    schema.refuses("UPDATE categories SET kind = 'other' WHERE id = 'c'");
}

// SP-002, Behavior 3; ADR 0011
#[test]
fn sp002_schema_the_age_of_a_rule_is_at_least_one_and_unique_for_the_owner() {
    let schema = Schema::with_one_of_each();
    let rule = |id: &str, owner: &str, text: &str, sequence: &str| {
        format!(
            "INSERT INTO rules VALUES
                 ('{id}', '{owner}', '{text}', '{text}', 'both', 'c', 'own', {sequence}, 'now')"
        )
    };
    schema.refuses(&rule("x", "o", "abc", "1"));
    schema.refuses(&rule("x", "o", "abc", "0"));
    schema.refuses(&rule("x", "o", "abc", "NULL"));
    schema.refuses(&rule("x", "o", "ab", "2"));
    schema.accepts(&rule("x", "o", "abc", "2"));
    schema.accepts(&rule("y", "p", "abc", "1"));
}

// SP-002, Behavior 3
#[test]
fn sp002_schema_an_account_takes_everything_under_it() {
    let schema = Schema::with_one_of_each();
    schema.refuses("DELETE FROM categories WHERE id = 'c'");
    schema.refuses("DELETE FROM rules WHERE id = 'r'");
    schema.accepts("DELETE FROM accounts WHERE id = 'a'");
    for table in [
        "column_mappings",
        "imports",
        "transactions",
        "category_assignments",
    ] {
        assert_eq!(schema.count(table), 0, "{table}");
    }
    assert_eq!(schema.count("rules WHERE id = 'r'"), 1);
}

// SP-002, Behavior 3
#[test]
fn sp002_schema_facts_have_the_form_of_the_design() {
    let schema = Schema::with_one_of_each();
    for date in ["2026-02-30", "28/02/2026", "2026-2-8", ""] {
        schema.refuses(&format!("UPDATE transactions SET movement_date = '{date}'"));
    }
    schema.refuses("UPDATE transactions SET amount_cents = 10.5");
    schema.refuses("UPDATE transactions SET amount_cents = 'ten'");
    schema.refuses("UPDATE transactions SET import_id = 'missing'");
    schema.refuses("UPDATE accounts SET type = 'savings'");
    schema.refuses("UPDATE category_assignments SET source = 'manual'");
    schema.accepts("UPDATE category_assignments SET source = 'manual', rule_id = NULL");
    schema.refuses("UPDATE category_assignments SET source = 'rule'");
    schema.refuses("UPDATE column_mappings SET debit_column = 'Débito'");
    schema.refuses("UPDATE column_mappings SET amount_mode = 'debit_credit'");
    schema.accepts(
        "UPDATE column_mappings SET amount_mode = 'debit_credit', amount_column = NULL,
             debit_column = 'Débito', credit_column = 'Crédito'",
    );
    schema.refuses("UPDATE column_mappings SET positive_is_spending = 1");
}

// Architecture 4.3
#[test]
fn sp002_schema_the_read_model_has_one_row_per_transaction() {
    let schema = Schema::with_one_of_each();
    let row = |id: &str| -> String {
        schema
            .connection
            .query_row(
                "SELECT concat_ws('|', owner_id, account_id, account_name, account_type,
                     import_id, movement_date, month, description, normalized_description,
                     amount_cents, direction, category_id, category_name, category_kind,
                     fixed_commitment, source)
                 FROM categorized_transactions WHERE transaction_id = ?1",
                [id],
                |row| row.get(0),
            )
            .unwrap()
    };
    assert_eq!(
        row("t"),
        "o|a|Conta|checking|i|2026-02-28|2026-02|LOJA|loja|-1050|out|c|Compras|spending|0|rule"
    );
    schema.accepts("UPDATE transactions SET amount_cents = 0");
    assert!(row("t").contains("|0|in|"), "zero is money in");
}
