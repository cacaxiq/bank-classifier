//! SP-019/TC-1 to TC-3 (API side): a file whose rows are in another account
//! is told with the import that brought them, and only a clear case waits for
//! a confirmation. Invented files built by the test.

use std::time::Instant;

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use rusqlite::params;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping, mapping_shown, Importing, IMPORT, PREVIEW};
use crate::sp003_upload::{new_account, new_account_of};
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp010_contract::import_address;

const FOUND: &str = "found_in_other_account";

/// A checking file with these purchases, one a day, each of its own amount.
fn purchases(days: impl IntoIterator<Item = u8>) -> Vec<u8> {
    let add = |file: Statement, day: u8| {
        file.movement(
            &format!("{day:02}-03-2026"),
            &format!("LOJA {day}"),
            -100 * i64::from(day),
        )
    };
    days.into_iter().fold(Statement::checking(), add).exported()
}

/// Imports into this account and answers with the id of the import.
async fn import(app: &mut Importing, account: &str, file: Vec<u8>) -> String {
    app.account = account.to_string();
    let import = app.import_as_proposed(file).await["import"]["id"].clone();
    import.as_str().unwrap().to_string()
}

async fn found(app: &mut Importing, account: &str, file: Vec<u8>) -> Value {
    app.account = account.to_string();
    app.preview(file, None).await[FOUND].clone()
}

async fn get(app: &Importing, address: &str) -> Value {
    let answer = app.running.get(address).await;
    answer.assert_status_ok();
    body(&answer)
}

// SP-019/TC-1
#[tokio::test]
async fn sp019_tc1_the_wrong_import_is_named_deleted_and_the_file_enters_once() {
    let mut app = Importing::start().await;
    let checking = app.account.clone();
    let card = new_account_of(&app.running, "Cartão", "credit_card").await;
    let file = purchases(1..=6);
    let wrong = import(&mut app, &card, file.clone()).await;

    let told = found(&mut app, &checking, file.clone()).await;
    let history = get(&app, IMPORT).await;
    let expected = json!({
        "account_id": card, "account_name": "Cartão", "row_count": 6, "file_row_count": 6,
        "confirmation_required": true, "import_id": wrong,
        "import_file_name": "extrato março.csv",
        "imported_at": history["items"][0]["imported_at"], "import_row_count": 6, "import_count": 1
    });
    assert_eq!(told, expected);

    let deleted = app.running.delete(&import_address(&wrong)).await;
    deleted.assert_status_ok();
    assert_eq!(found(&mut app, &checking, file.clone()).await, Value::Null);
    let columns = mapping_shown(&app.preview(file.clone(), None).await).clone();
    app.import(file, &columns).await;
    let page = get(&app, TRANSACTIONS).await;
    assert_eq!(page["total_count"], 6);
    assert_eq!(page["sum_cents"], -2_100);
    assert_eq!(get(&app, SUMMARY).await["spending_cents"], 2_100);
}

// SP-019/TC-2
#[tokio::test]
async fn sp019_tc2_a_small_overlap_is_told_and_does_not_stop_the_import() {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    let second = new_account(&app.running, "Conta 2").await;
    let known = import(&mut app, &first, purchases(1..=6)).await;
    let file = purchases(1..=14);
    let told = found(&mut app, &second, file.clone()).await;
    assert_eq!(told["account_id"], first);
    assert_eq!([&told["row_count"], &told["file_row_count"]], [6, 14]);
    assert_eq!(told["confirmation_required"], false);
    assert_eq!(told["import_id"], known);
    let columns = mapping_shown(&app.preview(file.clone(), None).await).clone();
    let stored = app.import(file, &columns).await;
    assert_eq!(stored["import"]["added_count"], 14);
}

// SP-019/TC-3
#[tokio::test]
async fn sp019_tc3_one_or_two_rows_never_stop_and_three_of_three_do() {
    for (rows, is_stopped) in [(1, false), (2, false), (3, true)] {
        let mut app = Importing::start().await;
        let first = app.account.clone();
        let second = new_account(&app.running, "Conta 2").await;
        let file = purchases(1..=rows);
        import(&mut app, &first, file.clone()).await;
        let told = found(&mut app, &second, file.clone()).await;
        assert_eq!(told["row_count"], rows);
        assert_eq!(told["confirmation_required"], is_stopped, "{rows} rows");
        let columns = mapping_shown(&app.preview(file.clone(), None).await).clone();
        let answer = app.send(IMPORT, file, Some(&columns)).await;
        if is_stopped {
            assert_problem(&answer, StatusCode::CONFLICT, FOUND);
            assert_eq!(app.count("imports"), 1);
            assert_eq!(app.count("transactions"), 3);
        } else {
            answer.assert_status(StatusCode::CREATED);
        }
    }
}

// Behavior 2: the import with most of the rows, not the newest nor the oldest.
#[tokio::test]
async fn sp019_the_import_with_most_of_the_rows_is_named() {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    let second = new_account(&app.running, "Conta 2").await;
    let mut imports = Vec::new();
    for days in [1..=2, 3..=6, 7..=9] {
        imports.push(import(&mut app, &first, purchases(days)).await);
    }
    let told = found(&mut app, &second, purchases(1..=9)).await;
    assert_eq!(told["row_count"], 9);
    assert_eq!(told["import_id"], imports[1]);
    assert_eq!(told["import_row_count"], 4);
    assert_eq!(told["import_count"], 3);
    // Days 4 to 9: three from each of the last two. The newest.
    let told = found(&mut app, &second, purchases(4..=9)).await;
    assert_eq!(told["import_id"], imports[2]);
    assert_eq!(told["import_row_count"], 3);
    // The one with days 1 and 2 has none of them.
    assert_eq!(told["import_count"], 2);
}

// The accounts and the imports of another owner are never looked at.
#[tokio::test]
async fn sp019_the_rows_of_another_owner_are_not_told() {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    let second = new_account(&app.running, "Conta 2").await;
    import(&mut app, &first, purchases(1..=6)).await;
    app.store()
        .execute_batch(&format!(
            "UPDATE accounts SET owner_id = 'second' WHERE id = '{first}';
             UPDATE imports SET owner_id = 'second' WHERE account_id = '{first}';
             UPDATE transactions SET owner_id = 'second' WHERE account_id = '{first}';"
        ))
        .unwrap();
    assert_eq!(
        found(&mut app, &second, purchases(1..=6)).await,
        Value::Null
    );
}

/// Measured and printed, not a gate:
/// `cargo test --release --test business sp019_times -- --nocapture`
#[tokio::test]
async fn sp019_times_with_twelve_accounts() {
    const HELD: usize = 5_000;
    let mut app = Importing::start().await;
    let row = |index: usize| {
        let (day, month) = (index % 28 + 1, index % 12 + 1);
        (day, month, format!("COMPRA {index} LOJA INVENTADA"))
    };
    for number in 0..12 {
        let account = new_account(&app.running, &format!("Conta {number}")).await;
        let mut store = app.store();
        let unit = store.transaction().unwrap();
        let import = format!("import-{number}");
        unit.execute(
            "INSERT INTO imports SELECT ?1, owner_id, id, 'a.csv', '2026-01-01T00:00:00Z', 0, 0, 0
             FROM accounts WHERE id = ?2",
            [&import, &account],
        )
        .unwrap();
        for index in 0..HELD {
            let (day, month, text) = row(index);
            unit.execute(
                "INSERT INTO transactions
                 SELECT ?1, owner_id, id, ?2, ?3, ?4, ?5, ?5, -100 FROM accounts WHERE id = ?6",
                params![
                    format!("{number}-{index}"),
                    import,
                    index as i64 + 1,
                    format!("2025-{month:02}-{day:02}"),
                    text,
                    account
                ],
            )
            .unwrap();
        }
        unit.commit().unwrap();
    }
    app.account = new_account(&app.running, "Outra").await;
    let mut file = "Data;Descrição;Montante\n".to_string();
    for index in 0..HELD {
        let (day, month, text) = row(index);
        file += &format!("{day:02}-{month:02}-2025;{text};-1,00\n");
    }
    let columns = mapping(1, "Data", "Descrição", "Montante");
    let started = Instant::now();
    let answer = app.send(PREVIEW, file.into(), Some(&columns)).await;
    let taken = started.elapsed();
    assert_eq!(body(&answer)[FOUND]["row_count"], HELD);
    println!("preview of {HELD} rows beside 12 accounts of {HELD}: {taken:?}");
}
