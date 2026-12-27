//! SP-010 and SP-016: 20 000 transactions and 200 rules, on the real process.
//! Measured and printed, not a gate.
//! `cargo test --release --test business sp010_times -- --nocapture`

use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::process::{command, data_folder, RunningProcess};
use crate::sp003_import::IMPORT;
use crate::sp004_contract::TRANSACTIONS;
use crate::sp006_contract::{category_of, RULES, RULE_PREVIEW};
use crate::sp010_contract::{import_address, rule_address};

const HELD: usize = 20_000;
const FILES: usize = 4;
const RULE_COUNT: usize = 200;
/// One row in ten is of the place whose rule is changed and deleted.
const MATCHED: usize = 2_000;

fn file(number: usize) -> String {
    let mut text = "Data;Descrição;Montante\n".to_string();
    for row in 0..HELD / FILES {
        let block = row / (HELD / MATCHED);
        let (day, month) = (block % 28 + 1, block % 12 + 1);
        let place = match row % (HELD / MATCHED) {
            0 => "GINASIO INVENTADO".to_string(),
            // Some hundred places, so that the sets are of many sizes.
            _ => format!("SITIO {} SEM REGRA", "ABCDEFGHIJ".repeat(1 + row % 9)),
        };
        text += &format!(
            "{day:02}-{month:02}-{};COMPRA {:04} {place} {row};-1,00\n",
            2022 + number,
            row % 10_000
        );
    }
    text
}

fn timed(name: &str, action: impl FnOnce() -> (u16, Value)) -> Value {
    let started = Instant::now();
    let (status, answer) = action();
    let taken = started.elapsed();
    assert!(status == 200 || status == 201, "{name}: {status}");
    println!("{name}: {taken:?}");
    assert!(taken < Duration::from_secs(60), "{name}: {taken:?}");
    answer
}

#[test]
fn sp010_times() {
    let folder = data_folder();
    // Nobody reads its log here, and one that fills would stop the process.
    let mut quiet = command(folder.path());
    quiet.stdout(Stdio::null());
    let process = RunningProcess::spawn(quiet, folder.path());
    let account = process.new_account("Conta");
    // Before any rule for them: all without a category.
    for number in 0..FILES {
        let result = process.import(&account, file(number).as_bytes());
        assert_eq!(result["import"]["added_count"], HELD / FILES);
    }
    let get = |address: &str| process.send_json("GET", address, &Value::Null);
    let (_, categories) = get("/api/categories");
    let of_kind = |kind: &str| {
        let mut all = categories.as_array().unwrap().iter();
        all.find(|one| one["kind"] == kind).unwrap()["id"].clone()
    };
    let (none, spending) = (of_kind("uncategorized"), of_kind("spending"));
    let none = none.as_str().unwrap();
    println!("{HELD} transactions, all without a category:");
    for (name, offset) in [("first", 0), ("last", HELD - 50)] {
        let address =
            format!("{TRANSACTIONS}?category_id={none}&order=most_repeated&offset={offset}");
        let page = timed(&format!("  {name} page, most repeated"), || get(&address));
        assert_eq!(page["total_count"], HELD);
        assert_eq!(page["items"].as_array().unwrap().len(), 50);
    }
    let newest = format!("{TRANSACTIONS}?category_id={none}");
    timed("  first page, newest", || get(&newest));

    let rule = |text: &str| json!({ "text": text, "direction": "both", "category_id": spending });
    let own = RULE_COUNT - get(RULES).1["total_count"].as_u64().unwrap() as usize;
    for number in 0..own - 1 {
        let text = format!("NADA COM ESTE NOME {number}");
        assert_eq!(process.send_json("POST", RULES, &rule(&text)).0, 201);
    }
    let send = |method: &str, address: &str, body: &Value| process.send_json(method, address, body);
    println!("with {RULE_COUNT} rules, one that decides {MATCHED}:");
    let taking = rule("GINASIO INVENTADO");
    let created = timed("  create", || send("POST", RULES, &taking));
    assert_eq!(created["changed_count"], MATCHED);
    assert_eq!(created["rule"]["sequence"], RULE_COUNT);
    let id = created["rule"]["id"].as_str().unwrap();
    let list = timed("  list of 200 rules", || get(&format!("{RULES}?limit=200")));
    assert_eq!(list["items"][RULE_COUNT - 1]["decided_count"], MATCHED);
    let mut change = rule("SITIO ABCDEFGHIJ SEM REGRA");
    change["rule_id"] = json!(id);
    let preview = timed("  preview of a change", || {
        send("POST", RULE_PREVIEW, &change)
    });
    let changed = timed("  change of the text", || {
        send(
            "PATCH",
            &rule_address(id),
            &json!({ "text": change["text"] }),
        )
    });
    let now = &changed["rule"]["decided_count"];
    assert_eq!(*now, preview["applies_count"]);
    assert_eq!(
        changed["changed_count"],
        MATCHED as u64 + now.as_u64().unwrap()
    );
    let back = json!({ "text": "GINASIO INVENTADO" });
    timed("  change back", || send("PATCH", &rule_address(id), &back));
    let deleted = timed("  delete the rule", || {
        send("DELETE", &rule_address(id), &Value::Null)
    });
    assert_eq!(deleted["changed_count"], MATCHED);

    let (_, page) = get(TRANSACTIONS);
    let address = category_of(page["items"][0]["id"].as_str().unwrap());
    let input = json!({ "category_id": spending });
    timed("  correct one movement", || send("PUT", &address, &input));
    let input = json!({ "category_id": none });
    timed("  take the category away", || send("PUT", &address, &input));

    println!("one import of {} movements among {HELD}:", HELD / FILES);
    let history = timed("  history", || get(IMPORT));
    let import = history["items"][FILES / 2]["id"].as_str().unwrap();
    let removed = timed("  delete the import", || {
        send("DELETE", &import_address(import), &Value::Null)
    });
    assert_eq!(removed["removed_transactions"], HELD / FILES);
    let started = Instant::now();
    let added: Vec<_> = (0..FILES)
        .map(|number| process.import(&account, file(number).as_bytes()))
        .map(|result| result["import"]["added_count"].as_u64().unwrap())
        .collect();
    println!("  the {FILES} files again: {:?}", started.elapsed());
    assert_eq!(added.iter().sum::<u64>(), (HELD / FILES) as u64);
    assert_eq!(get(TRANSACTIONS).1["total_count"], HELD);
}
