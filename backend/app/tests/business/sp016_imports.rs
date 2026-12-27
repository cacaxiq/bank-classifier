//! S-002/AC-10, S-008/AC-1 and AC-2 (API side), SP-016/TC-3: the history of
//! imports, and one import removed with its movements and nothing else.
//! Invented files built by the test.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use bank_classifier::testing::statements::{Pseudorandom, Statement};
use rusqlite::types::Value as Stored;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping_shown, Importing, IMPORT};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_rules::{state, Teaching, LEISURE, UNCATEGORIZED};
use crate::sp010_contract::{import_address, NOBODY};

type Row = (&'static str, &'static str, i64);

fn export(rows: &[Row]) -> Vec<u8> {
    rows.iter()
        .fold(Statement::checking(), |file, (date, text, cents)| {
            file.movement(date, text, *cents)
        })
        .exported()
}

fn id(import: &Value) -> String {
    import["id"].as_str().unwrap().to_string()
}

async fn import(app: &Teaching, account: &str, rows: &[Row]) -> Value {
    let form = |mapping: Option<&Value>| {
        let form = axum_test::multipart::MultipartForm::new()
            .add_text("account_id", account)
            .add_part(
                "file",
                axum_test::multipart::Part::bytes(export(rows)).file_name("extrato.csv"),
            );
        match mapping {
            Some(mapping) => form.add_text("mapping", mapping),
            None => form,
        }
    };
    let running = &app.app.running;
    let preview = running.post_form("/api/imports/preview", form(None)).await;
    let preview = body(&preview);
    let mapping = mapping_shown(&preview);
    // Two accounts of these tests may have the same rows on purpose.
    let form = form(Some(mapping)).add_text("other_account_confirmed", "true");
    let answer = running.post_form(IMPORT, form).await;
    answer.assert_status(StatusCode::CREATED);
    body(&answer)["import"].clone()
}

async fn delete(app: &Teaching, import: &str) -> Value {
    let answer = app.app.running.delete(&import_address(import)).await;
    answer.assert_status_ok();
    body(&answer)
}

/// Every row of every table, whole.
type Content = BTreeMap<String, Vec<Vec<Stored>>>;

fn content(app: &Importing) -> Content {
    let store = app.store();
    let tables: Vec<String> = store
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let rows_of = |table: String| {
        let mut statement = store
            .prepare(&format!("SELECT * FROM {table} ORDER BY 1"))
            .unwrap();
        let columns = statement.column_count();
        let rows = statement
            .query_map([], |row| (0..columns).map(|one| row.get(one)).collect())
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        (table, rows)
    };
    tables.into_iter().map(rows_of).collect()
}

/// `content` without the import, its transactions and their assignments,
/// taken out by the test and not by the store.
fn without(mut content: Content, import: &str) -> Content {
    let import = Stored::from(import.to_string());
    let of_import: Vec<_> = content["transactions"]
        .iter()
        .filter(|row| row[3] == import)
        .map(|row| row[0].clone())
        .collect();
    let mut keep = |table: &str, kept: &dyn Fn(&Vec<Stored>) -> bool| {
        content.get_mut(table).unwrap().retain(kept);
    };
    keep("imports", &|row| row[0] != import);
    keep("transactions", &|row| row[3] != import);
    keep("category_assignments", &|row| !of_import.contains(&row[0]));
    content
}

// S-002/AC-10
#[tokio::test]
async fn s002_ac10_the_history_tells_each_import_and_its_counts() {
    let app = Teaching::with(&[]).await;
    let empty = json!({ "items": [], "total_count": 0 });
    assert_eq!(app.get(IMPORT).await, empty);

    let first = Statement::checking()
        .movement("05-03-2026", "LOJA A", -100)
        .movement("04-03-2026", "LOJA B", -200);
    let second = first
        .clone()
        .movement("03-03-2026", "LOJA C", -300)
        .line("02-03-2026;02-03-2026;LOJA D;ver nota;Débito;1.00");
    let mut stored = Vec::new();
    for file in [first.exported(), second.exported(), first.exported()] {
        let result = app.app.import_as_proposed(file).await;
        stored.push(result["import"].clone());
    }
    // Whole seconds: the test says when each was made.
    let times = [
        "2026-03-06T10:00:00Z",
        "2026-03-07T09:00:00Z",
        "2026-03-07T10:00:00Z",
    ];
    for (import, time) in stored.iter_mut().zip(times) {
        app.app
            .store()
            .execute(
                "UPDATE imports SET imported_at = ?1 WHERE id = ?2",
                [time, import["id"].as_str().unwrap()],
            )
            .unwrap();
        import["imported_at"] = json!(time);
    }
    stored.reverse();
    let history = app.get(IMPORT).await;
    assert_eq!(history, json!({ "items": stored, "total_count": 3 }));
    let told: Vec<_> = stored
        .iter()
        .map(|import| {
            ["added", "skipped", "rejected", "transaction"]
                .map(|name| import[format!("{name}_count")].as_u64().unwrap())
        })
        .collect();
    assert_eq!(told, [[0, 2, 0, 0], [1, 2, 1, 1], [2, 0, 0, 2]]);
    for import in &stored {
        assert_eq!(import["file_name"], "extrato março.csv");
        assert_eq!(import["account_name"], "Conta à ordem");
        assert_eq!(import["account_id"], json!(app.app.account));
    }

    for (query, expected) in [
        ("limit=2", &stored[..2]),
        ("limit=2&offset=2", &stored[2..]),
        ("offset=3", &[]),
    ] {
        let page = app.get(&format!("{IMPORT}?{query}")).await;
        assert_eq!(page, json!({ "items": expected, "total_count": 3 }));
    }
}

// Behavior 1: made in the same second, the later one comes first, after a
// deletion too.
#[tokio::test]
async fn sp016_imports_of_the_same_second_are_told_the_later_one_first() {
    let app = Teaching::with(&[]).await;
    let mut made = Vec::new();
    for number in 0..10 {
        let stored = import(&app, &app.app.account, &[("01-01-2026", "LOJA", -1)]).await;
        made.push(id(&stored));
        let deleted = match number {
            4 => made.pop(),
            6 => Some(made.remove(2)),
            _ => None,
        };
        if let Some(deleted) = deleted {
            delete(&app, &deleted).await;
        }
    }
    app.app
        .store()
        .execute(
            "UPDATE imports SET imported_at = '2026-01-01T00:00:00Z'",
            [],
        )
        .unwrap();
    made.reverse();
    let mut seen = Vec::new();
    for offset in 0..made.len() {
        let page = app.get(&format!("{IMPORT}?limit=1&offset={offset}")).await;
        seen.push(id(&page["items"][0]));
    }
    assert_eq!(seen, made);
}

// Review of cycle 06, suggestion 4. No route removes a single movement, so the
// test does it in the store: what was added stays as it was told, and what is
// there now is what the confirmation shows and the deletion removes.
#[tokio::test]
async fn sp016_the_movements_that_exist_now_are_not_the_ones_that_were_added() {
    let app = Teaching::with(&[]).await;
    let stored = import(&app, &app.app.account, &JANUARY).await;
    app.app
        .store()
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             DELETE FROM transactions WHERE description = 'COMPRA CONTINENTE';",
        )
        .unwrap();
    let told = &app.get(IMPORT).await["items"][0];
    assert_eq!(told["added_count"], 4);
    assert_eq!(told["transaction_count"], 3);
    let removed = delete(&app, &id(&stored)).await;
    assert_eq!(removed["removed_transactions"], 3);
}

const JANUARY: [Row; 4] = [
    ("20-01-2026", "COMPRA CONTINENTE", -300),
    ("18-01-2026", "SITIO CENTRAL", -120),
    ("18-01-2026", "SITIO CENTRAL", -120),
    ("02-01-2026", "GINASIO INVENTADO", -3_000),
];
/// Has the first three of January too.
const FEBRUARY: [Row; 6] = [
    ("20-02-2026", "GINASIO INVENTADO", -3_000),
    ("16-02-2026", "TRF DE VENCIMENTO", 90_000),
    ("15-02-2026", "LOJA SEM REGRA", -700),
    JANUARY[0],
    JANUARY[1],
    JANUARY[2],
];

/// Two accounts, files that overlap, a rule taught and corrections by hand in
/// every import. The three imports: January and February of the first account,
/// and January of the second.
async fn prepared() -> (Teaching, [String; 3], String) {
    let app = Teaching::with(&[]).await;
    let other = new_account(&app.app.running, "Outra").await;
    let mine = app.app.account.clone();
    let january = import(&app, &mine, &JANUARY).await;
    let february = import(&app, &mine, &FEBRUARY).await;
    let theirs = import(&app, &other, &JANUARY).await;
    assert_eq!(february["skipped_count"], 3);
    app.teach("GINASIO INVENTADO", "both", LEISURE).await;
    let page = app.get(&format!("{TRANSACTIONS}?limit=200")).await;
    for import in [&january, &february, &theirs] {
        let mut items = page["items"].as_array().unwrap().iter();
        let one = items
            .find(|item| item["import_id"] == import["id"] && item["source"] != "manual")
            .unwrap();
        let input = json!({ "category_id": app.category("Saúde").await });
        let address = crate::sp006_contract::category_of(one["id"].as_str().unwrap());
        app.app
            .running
            .put(&address, &input)
            .await
            .assert_status_ok();
    }
    let imports = [id(&january), id(&february), id(&theirs)];
    (app, imports, other)
}

// S-008/AC-1: whichever import is removed, every other row of every table is
// as it was, byte for byte. Only the mapping of an account goes with the last
// import that used it (SP-007 after the security audit of cycle 07).
#[tokio::test]
async fn s008_ac1_an_import_is_removed_with_its_movements_and_nothing_else() {
    for removed in 0..3 {
        let (app, imports, other) = prepared().await;
        let import = &imports[removed];
        let before = content(&app.app);
        let answer = delete(&app, import).await;
        let expected = [4, 3, 4][removed];
        assert_eq!(answer, json!({ "removed_transactions": expected }));

        let after = content(&app.app);
        let mut expected_rows = without(before.clone(), import);
        if removed == 2 {
            let mappings = expected_rows.get_mut("column_mappings").unwrap();
            mappings.retain(|row| row[0] != Stored::Text(other.clone()));
            assert_eq!(mappings.len(), 1);
        }
        assert_eq!(after, expected_rows);
        for (table, fewer) in [
            ("imports", 1),
            ("transactions", expected),
            ("category_assignments", expected),
            ("rules", 0),
            ("categories", 0),
            ("accounts", 0),
        ] {
            assert_eq!(after[table].len() + fewer, before[table].len(), "{table}");
        }
        let broken: Vec<String> = app
            .app
            .store()
            .prepare("PRAGMA foreign_key_check")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(broken.is_empty());
    }
}

// S-008/AC-1, as it is seen.
#[tokio::test]
async fn s008_ac1_the_list_the_totals_the_history_and_the_accounts_agree() {
    let (app, [january, february, theirs], other) = prepared().await;
    let list = format!("{TRANSACTIONS}?limit=200");
    let before = app.get(&list).await;
    delete(&app, &january).await;

    let after = app.get(&list).await;
    let kept: Vec<_> = before["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["import_id"] != json!(january))
        .collect();
    assert_eq!(after["items"], json!(kept));
    assert_eq!(after["total_count"], 7);
    let sum: i64 = kept
        .iter()
        .map(|item| item["amount_cents"].as_i64().unwrap())
        .sum();
    assert_eq!(after["sum_cents"], sum);
    assert_eq!(app.get(SUMMARY).await["balance_cents"], sum);

    let history = app.get(IMPORT).await;
    assert_eq!(history["total_count"], 2);
    let mut left: Vec<_> = history["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(id)
        .collect();
    left.sort();
    let mut expected = [february, theirs];
    expected.sort();
    assert_eq!(left, expected);

    let accounts = app.get("/api/accounts").await;
    let counts: BTreeMap<_, _> = accounts
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (id(one), one["transaction_count"].as_u64().unwrap()))
        .collect();
    assert_eq!(counts[&app.app.account], 3);
    assert_eq!(counts[&other], 4);

    // Once removed, it is not there.
    let again = app.app.running.delete(&import_address(&january)).await;
    assert_problem(&again, StatusCode::NOT_FOUND, "not_found");
}

// S-008/AC-2
#[tokio::test]
async fn s008_ac2_the_same_file_enters_again_as_new() {
    let app = Teaching::with(&[]).await;
    let mine = app.app.account.clone();
    let first = import(&app, &mine, &JANUARY).await;
    app.correct("GINASIO INVENTADO", "Saúde").await;
    app.teach("GINASIO INVENTADO", "both", LEISURE).await;
    let removed = delete(&app, &id(&first)).await;
    assert_eq!(removed["removed_transactions"], 4);
    assert_eq!(app.get(TRANSACTIONS).await["total_count"], 0);
    assert_eq!(app.app.count("rules"), app.starting_rules() + 1);

    let again = import(&app, &mine, &JANUARY).await;
    assert_eq!(
        (&again["added_count"], &again["skipped_count"]),
        (&json!(4), &json!(0))
    );
    assert_ne!(again["id"], first["id"]);
    let page = app.get(TRANSACTIONS).await;
    let entered: Vec<_> = page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                item["description"].as_str().unwrap(),
                item["amount_cents"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(entered, JANUARY.map(|(_, text, cents)| (text, cents)));
    // The choice made by hand is gone; the rule taught stays and decides.
    assert_eq!(app.state("GINASIO INVENTADO").await, state(LEISURE, "rule"));
}

// SP-016/TC-3
#[tokio::test]
async fn sp016_tc3_the_second_of_two_overlapping_files_brings_back_what_is_missing() {
    let app = Teaching::with(&[]).await;
    let mine = app.app.account.clone();
    app.teach("SITIO CENTRAL", "out", LEISURE).await;
    let january = import(&app, &mine, &JANUARY).await;
    let february = import(&app, &mine, &FEBRUARY).await;
    delete(&app, &id(&january)).await;
    let page = app.get(TRANSACTIONS).await;
    assert_eq!(page["total_count"], 3, "what the two shared is gone too");

    let again = import(&app, &mine, &FEBRUARY).await;
    assert_eq!(again["added_count"], 3);
    assert_eq!(again["skipped_count"], 3);
    let page = app.get(TRANSACTIONS).await;
    let held: Vec<_> = page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["description"].as_str().unwrap())
        .collect();
    assert_eq!(held, FEBRUARY.map(|(_, text, _)| text));
    assert_eq!(app.state("SITIO CENTRAL").await, state(LEISURE, "rule"));
    // The first import of February still has only what it added.
    let history = app.get(IMPORT).await;
    let counts: BTreeMap<_, _> = history["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (id(one), one["transaction_count"].as_u64().unwrap()))
        .collect();
    assert_eq!(counts, [(id(&february), 3), (id(&again), 3)].into());
}

#[tokio::test]
async fn sp016_an_import_of_another_owner_or_of_nobody_stays_as_it_is() {
    let app = Teaching::with(&[("LOJA", -100)]).await;
    app.app
        .store()
        .execute_batch(
            "INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now');
             INSERT INTO categories VALUES ('c2', 'second', 'Lazer', 'lazer', 'spending', 0, 0);
             INSERT INTO imports VALUES ('i2', 'second', 'a2', 'a.csv', 'now', 1, 0, 0);
             INSERT INTO transactions
                 VALUES ('t2', 'second', 'a2', 'i2', 1, '2026-03-05', 'FITUP', 'fitup', -100);
             INSERT INTO category_assignments VALUES ('t2', 'c2', 'default', NULL);",
        )
        .unwrap();
    let before = content(&app.app);
    for unknown in ["i2", NOBODY, "%FF", "preview", "%25", "' OR 1=1 --"] {
        let refused = app
            .app
            .running
            .delete(&import_address(&unknown.replace(' ', "%20")))
            .await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }
    assert_eq!(content(&app.app), before);
    assert_eq!(app.get(IMPORT).await["total_count"], 1);
}

// Behavior 2: one unit of work. `RAISE(FAIL)` keeps what the statement had
// already removed, so only the unit of work can bring it back.
#[tokio::test]
async fn sp016_a_failure_in_the_middle_removes_nothing() {
    let (app, [january, ..], _) = prepared().await;
    for table in ["transactions", "category_assignments", "imports"] {
        let row = match table {
            "transactions" => "old.row_number > 14",
            "category_assignments" => "old.source = 'manual'",
            _ => "true",
        };
        app.app
            .store()
            .execute_batch(&format!(
                "CREATE TRIGGER breaks AFTER DELETE ON {table} WHEN {row}
                 BEGIN SELECT RAISE(FAIL, 'provoked'); END;"
            ))
            .unwrap();
        let before = content(&app.app);
        let failed = app.app.running.delete(&import_address(&january)).await;
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        assert_problem(&failed, status, "unexpected_error");
        assert_eq!(content(&app.app), before, "{table}");
        app.app
            .store()
            .execute_batch("DROP TRIGGER breaks")
            .unwrap();
    }
    assert_eq!(delete(&app, &january).await["removed_transactions"], 4);
}

// Imports, deletions and imports again in any order, against a model that
// knows only the rule of duplicates: what each import holds.
#[tokio::test]
async fn sp016_after_any_sequence_the_store_holds_what_the_files_say() {
    const DAYS: [&str; 3] = ["01-02-2026", "02-02-2026", "03-02-2026"];
    const PLACES: [&str; 3] = ["SITIO CENTRAL", "COMPRA CONTINENTE", "GINASIO INVENTADO"];
    let mut random = Pseudorandom::new(16);
    let app = Teaching::with(&[]).await;
    app.teach("GINASIO", "both", LEISURE).await;
    let accounts = [
        app.app.account.clone(),
        new_account(&app.app.running, "Outra").await,
    ];
    // By import: its account and what it added.
    let mut model: BTreeMap<String, (usize, Vec<Row>)> = BTreeMap::new();
    let (mut skipped_some, mut deletions) = (0, 0);
    for step in 0..80 {
        if model.len() > 3 && random.below(3) == 0 {
            let position = random.below(model.len());
            let import = model.keys().nth(position).unwrap().clone();
            let (_, rows) = model.remove(&import).unwrap();
            let removed = delete(&app, &import).await;
            assert_eq!(removed["removed_transactions"], rows.len(), "step {step}");
            deletions += 1;
        } else {
            let account = random.below(2);
            let rows: Vec<Row> = (0..1 + random.below(8))
                .map(|_| (DAYS[random.below(3)], PLACES[random.below(3)], -100))
                .collect();
            let mut held: Vec<Row> = model
                .values()
                .filter(|(of, _)| *of == account)
                .flat_map(|(_, rows)| rows.clone())
                .collect();
            let mut added = rows.clone();
            added.retain(|row| match held.iter().position(|one| one == row) {
                Some(position) => {
                    held.swap_remove(position);
                    false
                }
                None => true,
            });
            let stored = import(&app, &accounts[account], &rows).await;
            assert_eq!(stored["added_count"], added.len(), "step {step}");
            skipped_some += usize::from(added.len() < rows.len());
            model.insert(id(&stored), (account, added));
        }
        let mut expected: Vec<_> = model
            .iter()
            .flat_map(|(import, (account, rows))| {
                rows.iter().map(|(date, text, _)| {
                    let day = format!("2026-02-{}", &date[..2]);
                    let category = match *text {
                        "SITIO CENTRAL" => UNCATEGORIZED,
                        "COMPRA CONTINENTE" => "Supermercado",
                        _ => LEISURE,
                    };
                    let account = accounts[*account].clone();
                    (
                        import.clone(),
                        account,
                        day,
                        text.to_string(),
                        category.to_string(),
                    )
                })
            })
            .collect();
        expected.sort();
        let found: Vec<_> = app
            .app
            .store()
            .prepare(
                "SELECT import_id, account_id, movement_date, description, category_name
                 FROM categorized_transactions ORDER BY 1, 2, 3, 4",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(found, expected, "step {step}");
    }
    assert!(skipped_some > 20 && deletions > 15);
}
