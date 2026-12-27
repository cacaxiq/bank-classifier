//! Optional: the private exports in `BANK_CLASSIFIER_SAMPLES_DIR`, read by
//! the product into a temporary store (SP-003 and SP-004, "Tests").
//!
//! Nothing of a file is ever printed: a message has the position of the file
//! in the folder, line numbers and counts. For the same reason every check is
//! a plain boolean, never an assertion that prints what it compares.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use axum::http::StatusCode;
use axum_test::multipart::{MultipartForm, Part};
use bank_classifier::testing::read_lines;
use rusqlite::Connection;
use serde_json::Value;

use crate::sp001_protection::Running;
use crate::sp003_upload::new_account;

/// The column that only the export of a checking account has.
const BALANCE: &str = "Saldo";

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
    let mut checking = Vec::new();
    for (position, path) in (1..).zip(&files) {
        let content = std::fs::read(path).unwrap_or_else(|_| panic!("file {position}: not read"));
        if check(position, &content).await {
            checking.push((position, content));
        }
    }
    check_together(&checking).await;
    checking.reverse();
    check_together(&checking).await;
}

/// All the files of one checking account, in this order: each movement is
/// there once, and any file again adds nothing (S-002/AC-12).
async fn check_together(files: &[(usize, Vec<u8>)]) {
    if files.is_empty() {
        println!("no file with balances to import together");
        return;
    }
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let mut movements = HashSet::new();
    let mut totals = [0; 2];
    for (position, file) in files {
        let preview = preview(&running, &account, *position, file).await;
        let [added, skipped, rejected] =
            import(&running, &account, *position, file, &preview).await;
        let rows = data_rows(file, &preview);
        let is_whole = added + skipped + rejected == rows.len() as u64;
        assert!(is_whole, "file {position}: a row is not accounted for");
        totals = [totals[0] + added, totals[1] + skipped];
        let columns = movement_columns(&preview);
        movements.extend(rows.values().map(|fields| {
            columns.map(|column| {
                let text = fields.get(column).map_or("", String::as_str);
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            })
        }));
    }
    let [added, skipped] = totals;
    let (held, different) = (stored_amounts(&running).len(), movements.len());
    assert!(
        held == different && added == held as u64,
        "{held} transactions of {different} different movements"
    );
    for (position, file) in files {
        let preview = preview(&running, &account, *position, file).await;
        let [added, ..] = import(&running, &account, *position, file, &preview).await;
        assert!(added == 0, "file {position}: {added} added again");
    }
    println!(
        "{} files together: {added} added, {skipped} skipped, {different} different movements",
        files.len()
    );
}

/// Where the date, the amount, the description and the balance are.
fn movement_columns(preview: &Value) -> [usize; 4] {
    let mapping = &preview["proposed_mapping"];
    let mapped = |name: &str| mapping[name].as_str().unwrap_or_default();
    [
        mapped("date_column"),
        mapped("amount_column"),
        mapped("description_column"),
        BALANCE,
    ]
    .map(|name| column_of(preview, name).unwrap_or_else(|| panic!("a column is missing")))
}

/// Reads and imports one file into a store of its own. Whether it has balances:
/// the export of a checking account has them, the one of a card does not.
async fn check(position: usize, file: &[u8]) -> bool {
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let preview = preview(&running, &account, position, file).await;
    let [added, skipped, rejected] = import(&running, &account, position, file, &preview).await;

    let rows = data_rows(file, &preview);
    let count = rows.len() as u64;
    assert!(count > 0, "file {position}: no data row");
    assert!(rejected == 0, "file {position}: {rejected} rows rejected");
    assert!(
        added == count && skipped == 0,
        "file {position}: {added} imported of {count} rows"
    );
    let balance_column = column_of(&preview, BALANCE);
    let pairs = balance_column.map_or(0, |column| {
        check_balances(position, &stored_amounts(&running), &rows, column)
    });
    let [added_again, ..] = import(&running, &account, position, file, &preview).await;
    assert!(added_again == 0, "file {position}: added again");

    let header = &preview["header_row"];
    let is_asked = preview["mostly_money_in"] == true;
    println!(
        "file {position}: header on line {header}, {count} rows read, {rejected} rejected, \
         {added} imported, {pairs} pairs of balances checked, confirmation asked: {is_asked}"
    );
    balance_column.is_some()
}

async fn preview(running: &Running, account: &str, position: usize, file: &[u8]) -> Value {
    let answer = running
        .post_form("/api/imports/preview", form(account, file))
        .await;
    let is_read = answer.status_code() == StatusCode::OK;
    assert!(is_read, "file {position}: the preview is refused");
    let preview = parse(&answer.text(), position);
    let is_proposed = preview["proposed_mapping"].is_object();
    assert!(is_proposed, "file {position}: no mapping is proposed");
    let has_balance = column_of(&preview, BALANCE).is_some();
    let is_asked = preview["mostly_money_in"] == true;
    assert!(has_balance != is_asked, "file {position}: only a card asks");
    preview
}

/// Added, skipped and rejected. A file that is mostly money in must be refused
/// without the confirmation, and is then sent with it.
async fn import(
    running: &Running,
    account: &str,
    position: usize,
    file: &[u8],
    preview: &Value,
) -> [u64; 3] {
    let form = || form(account, file).add_text("mapping", preview["proposed_mapping"].to_string());
    let mut answer = running.post_form("/api/imports", form()).await;
    if preview["mostly_money_in"] == true {
        let is_refused = answer.status_code() == StatusCode::CONFLICT;
        assert!(is_refused, "file {position}: no confirmation was asked");
        let confirmed = form().add_text("money_in_confirmed", "true");
        answer = running.post_form("/api/imports", confirmed).await;
    }
    let is_imported = answer.status_code() == StatusCode::CREATED;
    assert!(is_imported, "file {position}: the import is refused");
    let result = parse(&answer.text(), position);
    ["added_count", "skipped_count", "rejected_count"]
        .map(|name| result["import"][name].as_u64().unwrap_or(u64::MAX))
}

fn form(account: &str, file: &[u8]) -> MultipartForm {
    MultipartForm::new()
        .add_text("account_id", account)
        .add_part("file", Part::bytes(file.to_vec()).file_name("sample.csv"))
}

/// The rows of the table, by line number.
fn data_rows(file: &[u8], preview: &Value) -> HashMap<u32, Vec<String>> {
    let header = preview["header_row"].as_u64().unwrap_or(0);
    read_lines(file)
        .unwrap_or_default()
        .into_iter()
        .filter(|(number, _)| u64::from(*number) > header)
        .filter(|(_, fields)| fields.iter().filter(|field| !field.is_empty()).count() >= 2)
        .collect()
}

fn column_of(preview: &Value, name: &str) -> Option<usize> {
    let columns = preview["columns"].as_array()?;
    columns.iter().position(|column| column == name)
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
