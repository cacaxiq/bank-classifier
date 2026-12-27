//! Optional: the private exports in `BANK_CLASSIFIER_SAMPLES_DIR`, read by
//! the product into a temporary store (SP-003, "Tests").
//!
//! Nothing of a file is ever printed: a message has the position of the file
//! in the folder, line numbers and counts. For the same reason every check is
//! a plain boolean, never an assertion that prints what it compares.

use std::collections::HashMap;
use std::path::PathBuf;

use axum::http::StatusCode;
use axum_test::multipart::{MultipartForm, Part};
use bank_classifier::testing::read_lines;
use rusqlite::Connection;
use serde_json::Value;

use crate::sp001_protection::Running;
use crate::sp003_upload::new_account;

#[tokio::test]
async fn real_samples() {
    let Some(folder) = std::env::var_os("BANK_CLASSIFIER_SAMPLES_DIR") else {
        println!("skipped: BANK_CLASSIFIER_SAMPLES_DIR not set");
        return;
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap_or_else(|_| panic!("the folder cannot be read"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "the folder has no CSV file");
    for (position, path) in (1..).zip(&files) {
        let content = std::fs::read(path).unwrap_or_else(|_| panic!("file {position}: not read"));
        check(position, content).await;
    }
}

async fn check(position: usize, file: Vec<u8>) {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let form = |mapping: &str| {
        MultipartForm::new()
            .add_text("account_id", &account)
            .add_part("file", Part::bytes(file.clone()).file_name("sample.csv"))
            .add_text("mapping", mapping)
    };

    let answer = running.post_form("/api/imports/preview", form("")).await;
    let is_read = answer.status_code() == StatusCode::OK;
    assert!(is_read, "file {position}: the preview is refused");
    let preview: Value = parse(&answer.text(), position);
    let is_proposed = preview["proposed_mapping"].is_object();
    assert!(is_proposed, "file {position}: no mapping is proposed");

    let mapping = preview["proposed_mapping"].to_string();
    let answer = running.post_form("/api/imports", form(&mapping)).await;
    let is_imported = answer.status_code() == StatusCode::CREATED;
    assert!(is_imported, "file {position}: the import is refused");
    let result: Value = parse(&answer.text(), position);
    let count = |name: &str| result["import"][name].as_u64().unwrap_or(u64::MAX);
    let (added, rejected) = (count("added_count"), count("rejected_count"));

    let header = preview["header_row"].as_u64().unwrap_or(0);
    let lines = read_lines(&file).unwrap_or_default();
    let rows: HashMap<u32, Vec<String>> = lines
        .into_iter()
        .filter(|(number, _)| u64::from(*number) > header)
        .filter(|(_, fields)| fields.iter().filter(|field| !field.is_empty()).count() >= 2)
        .collect();
    let data_rows = rows.len() as u64;
    assert!(data_rows > 0, "file {position}: no data row");
    assert!(rejected == 0, "file {position}: {rejected} rows rejected");
    assert!(
        added == data_rows,
        "file {position}: {added} imported of {data_rows} rows"
    );

    let balance_column = preview["columns"]
        .as_array()
        .and_then(|columns| columns.iter().position(|column| column == "Saldo"));
    let pairs = balance_column.map_or(0, |column| {
        check_balances(position, &stored_amounts(&running), &rows, column)
    });
    println!(
        "file {position}: header on line {header}, {data_rows} rows read, {rejected} rejected, \
         {added} imported, {pairs} pairs of balances checked"
    );
}

/// The newer balance is the older one plus the newer amount, for every pair
/// of neighbours: no row was lost, repeated or misread.
fn check_balances(
    position: usize,
    amounts: &[(u32, i64)],
    rows: &HashMap<u32, Vec<String>>,
    column: usize,
) -> usize {
    let balance = |number: u32| {
        rows.get(&number)
            .and_then(|fields| cents(fields.get(column)?))
            .unwrap_or_else(|| panic!("file {position}: no balance on line {number}"))
    };
    for pair in amounts.windows(2) {
        let ((newer, amount), (older, _)) = (pair[0], pair[1]);
        let holds = balance(newer) == balance(older) + amount;
        assert!(holds, "file {position}: line {newer} breaks the balance");
    }
    amounts.len() - 1
}

/// Line number and amount of every transaction, in the order of the file.
fn stored_amounts(running: &Running) -> Vec<(u32, i64)> {
    Connection::open(running.app.data_dir.join("bank-classifier.sqlite"))
        .unwrap()
        .prepare("SELECT row_number, amount_cents FROM transactions ORDER BY row_number")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Apart from the parser of the product, so that one checks the other.
fn cents(text: &str) -> Option<i64> {
    let (whole, decimals) = text.split_once('.')?;
    if decimals.len() != 2 {
        return None;
    }
    format!("{whole}{decimals}").parse().ok()
}

/// Without the message of the library, which may quote the answer.
fn parse(text: &str, position: usize) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| panic!("file {position}: the answer is no JSON"))
}
