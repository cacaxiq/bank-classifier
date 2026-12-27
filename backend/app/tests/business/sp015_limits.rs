//! SP-015/TC-8 and TC-12: the names of accounts and the size of an amount.

use axum::http::StatusCode;
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, mapping, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};

// SP-015/TC-8
#[tokio::test]
async fn sp015_tc8_the_name_of_an_account_is_kept_as_it_is_seen() {
    let running = Running::start();
    let create = |name: &'static str| {
        let input = json!({ "name": name, "type": "checking" });
        let running = &running;
        async move { running.post("/api/accounts", &input).await }
    };
    assert_problem(
        &create("\u{200B}").await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation_failed",
    );
    for (name, kept) in [
        ("Con\u{202E}ta", "Conta"),
        ("Conta\nCGD", "Conta CGD"),
        ("Cartão Millennium", "Cartão Millennium"),
    ] {
        let created = create(name).await;
        created.assert_status(StatusCode::CREATED);
        assert_eq!(body(&created)["name"], kept);
    }
    let taken = create("cartão millennium\u{200B}").await;
    assert_problem(&taken, StatusCode::CONFLICT, "name_taken");

    let accounts = body(&running.get("/api/accounts").await);
    let names: Vec<_> = accounts
        .as_array()
        .unwrap()
        .iter()
        .map(|account| account["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Cartão Millennium", "Conta", "Conta CGD"]);
}

fn file(amounts: impl IntoIterator<Item = &'static str>) -> Vec<u8> {
    let mut file = "Data;Descrição;Montante\n".to_string();
    for amount in amounts {
        file += &format!("05-03-2026;LOJA;{amount}\n");
    }
    file.into()
}

// SP-015/TC-12
#[tokio::test]
async fn sp015_tc12_an_amount_has_at_most_nine_digits_before_the_decimals() {
    let app = Importing::start().await;
    let columns = mapping(1, "Data", "Descrição", "Montante");
    let amounts = ["-999.999.999,99", "-1000000000,00", "-1.000.000.000,00"];
    let result = app.import(file(amounts), &columns).await;
    assert_eq!(result["import"]["added_count"], 1);
    assert_eq!(result["import"]["rejected_count"], 2);
    let reasons: Vec<_> = result["rejected_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["reason"].as_str().unwrap())
        .collect();
    assert_eq!(reasons, ["amount_unreadable"; 2]);
    let list = body(&app.running.get(TRANSACTIONS).await);
    assert_eq!(list["sum_cents"], -99_999_999_999_i64);
}

// SP-015/TC-12
#[tokio::test]
async fn sp015_tc12_two_full_files_of_the_largest_amount_are_added_up_exactly() {
    const ROWS: usize = 49_990;
    const SUM: i64 = -99_999_999_999 * 2 * ROWS as i64;
    let mut app = Importing::start().await;
    let columns = mapping(1, "Data", "Descrição", "Montante");
    let full = file(std::iter::repeat_n("-999.999.999,99", ROWS));
    app.import(full.clone(), &columns).await;
    app.account = new_account(&app.running, "Outra conta").await;
    let second: Value = app.import_as_proposed(full).await;
    assert_eq!(second["import"]["added_count"], ROWS);

    let list = body(&app.running.get(TRANSACTIONS).await);
    assert_eq!(list["total_count"], 2 * ROWS);
    assert_eq!(list["sum_cents"], SUM);
    let summary = body(&app.running.get(SUMMARY).await);
    assert_eq!(summary["spending_cents"], -SUM);
    assert_eq!(summary["balance_cents"], SUM);
}
