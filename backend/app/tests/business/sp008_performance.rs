//! SP-008 with 20 000 transactions, on the real process: a category changed and
//! deleted, and a rule changed and deleted that leaves many set by hand.
//! Measured and printed, not a gate.
//! `cargo test --release --test business sp008_times -- --nocapture`

use std::process::Stdio;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::process::{command, data_folder, RunningProcess};
use crate::sp006_contract::{RULES, RULE_PREVIEW};
use crate::sp010_contract::rule_address;
use crate::sp020_contract::{category_address, CATEGORIES};

const HELD: usize = 20_000;
const FILES: usize = 4;
/// Half of what is held is of the place, and half of that is set by hand.
const DECIDED: usize = 5_000;

fn file(number: usize) -> String {
    let rows = (0..HELD / FILES).map(|row| {
        let place = ["GINASIO INVENTADO", "SITIO SEM REGRA"][row % 2];
        let (day, month) = (row / 2 % 28 + 1, row / 56 % 12 + 1);
        let year = 2022 + number;
        format!("{day:02}-{month:02}-{year};COMPRA {place} {row};-1,00\n")
    });
    std::iter::once("Data;Descrição;Montante\n".to_string())
        .chain(rows)
        .collect()
}

#[test]
fn sp008_times() {
    let folder = data_folder();
    let mut quiet = command(folder.path());
    quiet.stdout(Stdio::null());
    let process = RunningProcess::spawn(quiet, folder.path());
    let account = process.new_account("Conta");
    for number in 0..FILES {
        let result = process.import(&account, file(number).as_bytes());
        assert_eq!(result["import"]["added_count"], HELD / FILES);
    }
    let timed = |name: &str, method: &str, address: &str, body: &Value| {
        let started = Instant::now();
        let (status, answer) = process.send_json(method, address, body);
        let taken = started.elapsed();
        assert!(status == 200 || status == 201, "{name}: {status}");
        println!("{name}: {taken:?}");
        assert!(taken < Duration::from_secs(60), "{name}: {taken:?}");
        answer
    };
    let new_category = |name: &str| {
        let input = json!({ "name": name, "kind": "spending" });
        let created = timed("create a category", "POST", CATEGORIES, &input);
        created["id"].as_str().unwrap().to_string()
    };
    let (first, second) = (new_category("Um"), new_category("Dois"));
    // Half of the place by hand, straight to the store.
    let by_hand = Connection::open(folder.path().join("bank-classifier.sqlite"))
        .unwrap()
        .execute(
            "UPDATE category_assignments SET source = 'manual', category_id = ?1
             WHERE transaction_id IN (SELECT id FROM transactions
                 WHERE normalized_description LIKE '%ginasio%' AND row_number % 4 = 2)",
            [&first],
        )
        .unwrap();
    assert_eq!(by_hand, DECIDED);

    let rule = json!({ "text": "GINASIO", "direction": "both", "category_id": first });
    let created = timed("create the rule", "POST", RULES, &rule);
    assert_eq!(created["changed_count"], DECIDED);
    let id = created["rule"]["id"].as_str().unwrap();
    let mut other = json!({ "text": "SITIO", "direction": "both", "category_id": second });
    other["rule_id"] = json!(id);
    let preview = timed("preview the change", "POST", RULE_PREVIEW, &other);
    assert_eq!(preview["released_count"], DECIDED);
    let changed = timed("change the rule", "PATCH", &rule_address(id), &other);
    assert_eq!(changed["left_by_hand"]["transaction_count"], DECIDED);
    timed("change it back", "PATCH", &rule_address(id), &rule);
    let deleted = timed("delete the rule", "DELETE", &rule_address(id), &Value::Null);
    assert_eq!(deleted["changed_count"], DECIDED);
    assert_eq!(deleted["left_by_hand"]["transaction_count"], DECIDED);

    timed("create the rule again", "POST", RULES, &rule);
    let kind = json!({ "kind": "internal_transfer" });
    let address = category_address(&first);
    let changed = timed("change the kind", "PATCH", &address, &kind);
    assert_eq!(changed["transaction_count"], HELD / 2);
    let deletion = format!("{address}?move_to={second}");
    let deleted = timed("join the category", "DELETE", &deletion, &Value::Null);
    assert_eq!(deleted["moved_transactions"], HELD / 2);
    assert_eq!(deleted["moved_rules"], 1);
    let deletion = format!(
        "{}?move_to={}&rules=delete",
        category_address(&second),
        new_category("Três")
    );
    let deleted = timed("delete the category", "DELETE", &deletion, &Value::Null);
    assert_eq!(deleted["moved_transactions"], HELD / 2);
    assert_eq!(deleted["deleted_rules"].as_array().unwrap().len(), 1);
}
