//! SP-006/TC-5: 20 000 transactions and 200 rules, on the real process.
//! Measured and printed, not a gate.
//! `cargo test --release --test business sp006_tc5 -- --nocapture`

use std::time::Instant;

use serde_json::{json, Value};

use crate::process::{data_folder, RunningProcess};
use crate::sp004_contract::TRANSACTIONS;
use crate::sp006_contract::{category_of, RULES};

const HELD: usize = 20_000;
const FILES: usize = 4;
const RULE_COUNT: u64 = 200;
const MATCHED: usize = 2_000;

#[test]
fn sp006_tc5_times() {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let input = json!({ "name": "Conta", "type": "checking" });
    let (_, account) = process.send_json("POST", "/api/accounts", &input);
    let account = account["id"].as_str().unwrap();
    for file in 0..FILES {
        let mut text = "Data;Descrição;Montante\n".to_string();
        for row in 0..HELD / FILES {
            // Every date has movements of both places.
            let block = row / (HELD / MATCHED);
            let (day, month) = (block % 28 + 1, block % 12 + 1);
            let place = if row % (HELD / MATCHED) == 0 {
                "GINASIO INVENTADO"
            } else {
                "SITIO SEM REGRA"
            };
            text += &format!(
                "{day:02}-{month:02}-{};COMPRA {:04} {place} {row};-1,00\n",
                2022 + file,
                row % 10_000
            );
        }
        let result = process.import(account, text.as_bytes());
        assert_eq!(result["import"]["added_count"], HELD / FILES);
    }
    let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
    let category = &categories[0]["id"];
    let rule = |text: &str| json!({ "text": text, "direction": "both", "category_id": category });
    let mut newest = 0;
    for number in 0.. {
        if newest == RULE_COUNT {
            break;
        }
        let text = format!("NADA COM ESTE NOME {number}");
        let (status, outcome) = process.send_json("POST", RULES, &rule(&text));
        assert_eq!(status, 201);
        newest = outcome["rule"]["sequence"].as_u64().unwrap();
    }

    let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
    let mut items = page["items"].as_array().unwrap().iter();
    let is_matched = |item: &&Value| item["description"].as_str().unwrap().contains("GINASIO");
    let transaction = items.find(is_matched).unwrap();
    let address = category_of(transaction["id"].as_str().unwrap());
    let started = Instant::now();
    let input = json!({ "category_id": category });
    let (status, correction) = process.send_json("PUT", &address, &input);
    let corrected = started.elapsed();
    assert_eq!(status, 200);
    let proposal = &correction["rule_proposal"];
    assert_eq!(proposal["text"], "GINASIO INVENTADO");
    assert_eq!(proposal["preview"]["applies_count"], MATCHED - 1);

    let started = Instant::now();
    let (status, outcome) = process.send_json("POST", RULES, &rule("GINASIO INVENTADO"));
    let created = started.elapsed();
    assert_eq!(status, 201);
    assert_eq!(outcome["changed_count"], MATCHED - 1);
    println!(
        "{HELD} transactions, {RULE_COUNT} rules: corrected in {corrected:?}, \
         rule that takes {} created in {created:?} (target 2 s each)",
        MATCHED - 1
    );
}
