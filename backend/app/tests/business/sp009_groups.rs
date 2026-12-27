//! S-006 (API side) and SP-009/TC-2 and TC-3: the places where money went or
//! came from, and the rule that is proposed for one. Invented files built by
//! the test.

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::process::RunningProcess;
use crate::report_model::{Ledger, CATEGORIES as OF_THE_LEDGER};
use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::{category_of, RULES, RULE_PREVIEW};
use crate::sp009_model::nine;
use crate::sp010_contract::{import_address, NOBODY};
use crate::sp012_report::get;
use crate::sp020_contract::CATEGORIES;
use crate::sp021_contract::GROUPS;

/// Imports movements, `dd-mm-2026`, into the account chosen in `app`.
async fn import(app: &Importing, movements: &[(&str, &str, i64)]) -> Value {
    let file = movements
        .iter()
        .fold(Statement::checking(), |file, (day, description, cents)| {
            file.movement(&format!("{day}-2026"), description, *cents)
        });
    app.import_as_proposed(file.exported()).await
}

async fn groups(running: &Running, query: &str) -> Vec<Value> {
    let page = get(running, &format!("{GROUPS}?{query}")).await;
    let items = page["items"].as_array().unwrap().clone();
    assert_eq!(page["total_count"], items.len());
    items
}

/// Name, number of transactions and total.
fn told(groups: &[Value]) -> Vec<(&str, u64, i64)> {
    let text = |one: &'_ Value| one["transaction_count"].as_u64().unwrap();
    groups
        .iter()
        .map(|one| {
            let total = one["total_cents"].as_i64().unwrap();
            (one["name"].as_str().unwrap(), text(one), total)
        })
        .collect()
}

async fn category(running: &Running, name: &str) -> Value {
    let categories = body(&running.get(CATEGORIES).await);
    let mut categories = categories.as_array().unwrap().iter();
    categories.find(|one| one["name"] == name).unwrap()["id"].clone()
}

async fn list(running: &Running, group: &Value, query: &str) -> Vec<Value> {
    let id = group["group_id"].as_str().unwrap();
    let address = format!("{TRANSACTIONS}?group_id={id}&counted_as=counted&{query}");
    let page = get(running, &address).await;
    page["items"].as_array().unwrap().clone()
}

/// The three of S-006/AC-1.
const PINGO_DOCE: [(&str, &str, i64); 3] = [
    ("17-03", "Compra 5521 Pingo Doce Gaia", -1_200),
    ("10-03", "COMPRA 9876 PINGO DOCE GAIA", -3_550),
    ("03-03", "COMPRA 1234 PINGO DOCE GAIA", -2_000),
];

// S-006/AC-1
#[tokio::test]
async fn s006_ac1_descriptions_that_differ_only_in_numbers_and_case_are_one_group() {
    let app = Importing::start().await;
    import(&app, &PINGO_DOCE).await;
    let march = groups(&app.running, "direction=out&from=2026-03&to=2026-03").await;
    assert_eq!(told(&march), [("Compra Pingo Doce Gaia", 3, 6_750)]);
}

// S-006/AC-2
#[tokio::test]
async fn s006_ac2_each_group_has_its_figures_and_its_category_the_largest_first() {
    let app = Importing::start().await;
    let running = &app.running;
    import(
        &app,
        &[
            ("20-03", "COMPRA 1111 LOJA AZUL", -1_000),
            ("19-03", "COMPRA 2222 LOJA AZUL", -1_001),
            ("18-03", "RENDA INVENTADA", -50_000),
            ("17-03", "ZEBRA INVENTADA", -2_001),
        ],
    )
    .await;
    let all = groups(running, "direction=out").await;
    let expected = [
        ("RENDA INVENTADA", 1, 50_000),
        ("COMPRA LOJA AZUL", 2, 2_001),
        ("ZEBRA INVENTADA", 1, 2_001),
    ];
    assert_eq!(told(&all), expected);
    let blue = &all[1];
    // 10,005 is rounded away from zero.
    assert_eq!(blue["average_cents"], 1_001);
    assert_eq!(blue["rule_text"], "LOJA AZUL");
    assert_eq!(blue["category_name"], "Por categorizar");
    let uncategorized = category(running, "Por categorizar").await;
    assert_eq!(blue["category_id"], uncategorized);

    // One of the two in another category: "várias" on the screen.
    let one = &list(running, blue, "").await[1];
    let input = json!({ "category_id": category(running, "Compras").await });
    let address = category_of(one["id"].as_str().unwrap());
    running.put(&address, &input).await.assert_status_ok();
    let blue = &groups(running, "direction=out").await[1];
    assert!(blue.get("category_id").is_none());
    assert!(blue.get("category_name").is_none());
    assert_eq!(blue["total_cents"], 2_001);
}

// S-006/AC-3
#[tokio::test]
async fn s006_ac3_the_groups_are_of_the_period_the_account_and_the_direction() {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    let here = [
        ("20-03", "LOJA 1", -100),
        ("20-02", "LOJA 2", -20),
        ("20-01", "LOJA 3", -3),
        ("19-01", "LOJA 4", 7_000),
    ];
    import(&app, &here).await;
    app.account = new_account(&app.running, "Outra").await;
    let there = [
        ("21-02", "LOJA 5", -50_000),
        ("21-02", "CAFE INVENTADO", -1),
    ];
    import(&app, &there).await;
    let first = format!("&account_id={first}");
    for (query, expected) in [
        (
            "direction=out",
            vec![("LOJA", 4, 50_123), ("CAFE INVENTADO", 1, 1)],
        ),
        ("direction=in", vec![("LOJA", 1, 7_000)]),
        ("direction=in&from=2026-02", vec![]),
        (
            "direction=out&from=2026-03&to=2026-03",
            vec![("LOJA", 1, 100)],
        ),
        ("direction=out&to=2026-01", vec![("LOJA", 1, 3)]),
        (
            &format!("direction=out&from=2026-01&to=2026-02{first}"),
            vec![("LOJA", 2, 23)],
        ),
        (&format!("direction=out{first}"), vec![("LOJA", 3, 123)]),
    ] {
        let found = groups(&app.running, query).await;
        assert_eq!(told(&found), expected, "{query}");
    }
    // A page of them, and past the end.
    for (page, names) in [
        ("limit=1", vec!["LOJA"]),
        ("limit=1&offset=1", vec!["CAFE INVENTADO"]),
        ("offset=2", vec![]),
    ] {
        let page = get(&app.running, &format!("{GROUPS}?direction=out&{page}")).await;
        assert_eq!(page["total_count"], 2);
        let items = page["items"].as_array().unwrap();
        let of_page: Vec<_> = items.iter().map(|one| &one["name"]).collect();
        assert_eq!(of_page, names);
    }
}

// S-006/AC-4 (API side)
#[tokio::test]
async fn s006_ac4_the_list_of_a_group_has_its_whole_descriptions_and_its_total() {
    let app = Importing::start().await;
    import(&app, &PINGO_DOCE).await;
    import(&app, &[("18-03", "PINGO DOCE PORTO", -1)]).await;
    let all = groups(&app.running, "direction=out").await;
    let items = list(&app.running, &all[0], "direction=out").await;
    let shown: Vec<_> = items
        .iter()
        .map(|one| {
            assert_eq!(one["account_id"], app.account.as_str());
            assert!(one["account_name"].is_string());
            let date = one["movement_date"].as_str().unwrap();
            let description = one["description"].as_str().unwrap();
            (date, description, one["amount_cents"].as_i64().unwrap())
        })
        .collect();
    let day = |date: &str| format!("2026-{}-{}", &date[3..], &date[..2]);
    let expected = PINGO_DOCE.map(|(date, text, cents)| (day(date), text, cents));
    let expected: Vec<_> = expected
        .iter()
        .map(|(date, text, cents)| (date.as_str(), *text, *cents))
        .collect();
    assert_eq!(shown, expected);
}

// S-006/AC-5
#[tokio::test]
async fn s006_ac5_internal_transfers_are_in_no_group() {
    let app = Importing::start().await;
    let running = &app.running;
    let movements = [
        ("20-03", "VIS PAGAMENTO CARTAO DE CREDITO", -90_000),
        ("19-03", "PASSAGEM INVENTADA 1", -100),
        ("18-03", "PASSAGEM INVENTADA 2", -50),
        ("17-03", "PASSAGEM INVENTADA 3", 700),
    ];
    import(&app, &movements).await;
    let all = groups(running, "direction=out").await;
    assert_eq!(told(&all), [("PASSAGEM INVENTADA", 2, 150)]);
    // One of them is moved to such a category: the other one stays.
    let newest = &list(running, &all[0], "direction=out").await[0];
    let own = category(running, "Transferência entre contas próprias").await;
    let address = category_of(newest["id"].as_str().unwrap());
    let input = json!({ "category_id": own });
    running.put(&address, &input).await.assert_status_ok();
    let all = groups(running, "direction=out").await;
    assert_eq!(told(&all), [("PASSAGEM INVENTADA", 1, 50)]);
    let money_in = groups(running, "direction=in").await;
    assert_eq!(told(&money_in), [("PASSAGEM INVENTADA", 1, 700)]);
}

// S-006/AC-6
#[tokio::test]
async fn s006_ac6_what_occurs_once_is_a_group_of_one() {
    let app = Importing::start().await;
    import(&app, &[("20-03", "COMPRA 1234 LOJA SOZINHA", -1_999)]).await;
    let all = groups(&app.running, "direction=out").await;
    assert_eq!(told(&all), [("COMPRA LOJA SOZINHA", 1, 1_999)]);
    assert_eq!(all[0]["average_cents"], 1_999);
}

// S-006/AC-7 (API side): the text proposed takes the whole group, without
// touching what was set by hand nor what an older rule decided.
#[tokio::test]
async fn s006_ac7_a_rule_with_the_text_of_the_group_takes_all_of_it() {
    let app = Importing::start().await;
    let running = &app.running;
    let movements = [
        ("20-03", "COMPRA 5521 GINASIO INVENTADO", -100),
        ("19-03", "COMPRA 1234 GINASIO INVENTADO", -200),
        ("18-03", "COMPRA 9999 GINASIO INVENTADO", -300),
        ("17-03", "ACERTO 9999 GINASIO INVENTADO", 50),
    ];
    import(&app, &movements).await;
    let group = &groups(running, "direction=out").await[0];
    assert_eq!(group["name"], "COMPRA GINASIO INVENTADO");
    assert_eq!(group["rule_text"], "GINASIO INVENTADO");
    let teach = async |text: &Value, name: &str| {
        let id = category(running, name).await;
        let rule = json!({ "text": text, "direction": "out", "category_id": id });
        let created = running.post(RULES, &rule).await;
        created.assert_status(StatusCode::CREATED);
        body(&created)
    };
    teach(&group["rule_text"], "Saúde").await;
    let of_group = &groups(running, "direction=out").await[0];
    assert_eq!(of_group["category_name"], "Saúde");
    // The other direction was not asked for.
    let refund = &groups(running, "direction=in").await[0];
    assert_eq!(refund["category_name"], "Por categorizar");

    // The oldest rule goes on deciding, whatever is taught later.
    teach(&group["rule_text"], "Compras").await;
    let of_group = &groups(running, "direction=out").await[0];
    assert_eq!(of_group["category_name"], "Saúde");
}

// SP-009, "Tests": a deleted import takes its movements out of every group, and
// a group that has none left is gone.
#[tokio::test]
async fn sp009_what_was_deleted_is_in_no_group() {
    let app = Importing::start().await;
    let running = &app.running;
    import(&app, &[("03-03", "LOJA 1", -100)]).await;
    let newer = [("20-03", "LOJA 2", -900), ("20-03", "OUTRA", -5)];
    let newer = import(&app, &newer).await;
    let all = groups(running, "direction=out").await;
    assert_eq!(told(&all), [("LOJA", 2, 1_000), ("OUTRA", 1, 5)]);
    let import = import_address(newer["import"]["id"].as_str().unwrap());
    running.delete(&import).await.assert_status_ok();
    let left = groups(running, "direction=out").await;
    assert_eq!(told(&left), [("LOJA", 1, 100)]);
    // The one who had it open is told so.
    let old = all[0]["group_id"].as_str().unwrap();
    let gone = running.get(&format!("{TRANSACTIONS}?group_id={old}")).await;
    assert_problem(&gone, StatusCode::NOT_FOUND, "not_found");
}

// SP-009/TC-2
#[tokio::test]
async fn sp009_tc2_two_numbers_are_two_people_and_two_entities_two_places() {
    let app = Importing::start().await;
    let running = &app.running;
    let (ana, rui) = (nine("91", "7"), nine("93", "4"));
    let ana_twice = format!("MBWAY {ana}");
    let rui_once = format!("MBWAY {rui}");
    let water = [
        format!("PAG SERV 12345/{}", nine("50", "1")),
        format!("PAG SERV 12345 {}", nine("91", "2")),
    ];
    let gas = format!("PAG SERV 67890/{}", nine("50", "1"));
    let movements = [
        ("20-03", ana_twice.as_str(), -1_000),
        ("19-03", ana_twice.as_str(), -500),
        ("18-03", rui_once.as_str(), -900),
        ("17-03", water[0].as_str(), -300),
        ("16-03", water[1].as_str(), -400),
        ("15-03", gas.as_str(), -200),
    ];
    import(&app, &movements).await;
    let all = groups(running, "direction=out").await;
    let expected = [
        (ana_twice.as_str(), 2, 1_500),
        (rui_once.as_str(), 1, 900),
        ("PAG SERV 12345", 2, 700),
        ("PAG SERV 67890", 1, 200),
    ];
    assert_eq!(told(&all), expected);
    let summary = get(running, SUMMARY).await;
    assert_eq!(summary["top_spending_groups"], json!(all));

    // One category for each: every group ends whole in its own.
    let names = ["Compras", "Lazer e cultura", "Contas da casa", "Saúde"];
    let mut chosen = Vec::new();
    for name in names {
        let categories = body(&running.get(CATEGORIES).await);
        let mut categories = categories.as_array().unwrap().clone();
        categories.retain(|one| one["kind"] == "spending");
        let position = names.iter().position(|one| *one == name).unwrap();
        chosen.push(categories[position].clone());
    }
    for (group, category) in all.iter().zip(&chosen) {
        let list = list(running, group, "direction=out").await;
        assert_eq!(group["transaction_count"], list.len());
        assert_eq!(group["rule_text"], group["name"]);
        let rule = json!({
            "text": group["rule_text"], "direction": "out", "category_id": category["id"]
        });
        let created = running.post(RULES, &rule).await;
        created.assert_status(StatusCode::CREATED);
        assert_eq!(body(&created)["changed_count"], group["transaction_count"]);
    }
    let after = groups(running, "direction=out").await;
    assert_eq!(told(&after), expected);
    let categories: Vec<_> = after.iter().map(|one| &one["category_id"]).collect();
    let expected: Vec<_> = chosen.iter().map(|one| &one["id"]).collect();
    assert_eq!(categories, expected);
}

/// SP-009/TC-3: measured and printed, with a limit that only a mistake meets.
/// `cargo test --release --test business sp009_tc3 -- --nocapture`
#[tokio::test]
async fn sp009_tc3_times_with_20000_movements() {
    let running = Running::start();
    let ledger = Ledger::random(&running, 24, 20_000, 24).await;
    let store = running.app.data_dir.join("bank-classifier.sqlite");
    // The places of the ledger are few; here one movement in four has its own.
    let open = rusqlite::Connection::open(&store).unwrap();
    open.execute_batch(
        "UPDATE transactions SET description = description || ' ' || char(
             65 + row_number % 26, 65 + row_number / 26 % 26, 65 + row_number / 676 % 26)
         WHERE row_number % 4 = 0;
         UPDATE transactions SET normalized_description = lower(description);",
    )
    .unwrap();
    drop(open);
    assert_eq!(ledger.category_ids.len(), OF_THE_LEDGER.len());
    let folder = crate::process::data_folder();
    std::fs::copy(&store, folder.path().join("bank-classifier.sqlite")).unwrap();
    let process = RunningProcess::start(folder.path());
    for direction in ["out", "in"] {
        let started = Instant::now();
        let address = format!("{GROUPS}?direction={direction}&limit=200");
        let (status, told) = process.send_json("GET", &address, &Value::Null);
        let taken = started.elapsed();
        assert_eq!(status, 200);
        let count = &told["total_count"];
        assert!(count.as_u64() > Some(500), "{count}");
        println!("groups, {direction}, 20000 movements, {count} groups: {taken:?} (target 2 s)");
        assert!(taken < Duration::from_secs(30), "{taken:?}");
    }
}

// QA of cycle 10, finding 1: before and after, she is told how many of the
// group stay out, and why each of them can.
#[tokio::test]
async fn sp009_the_rule_says_how_many_of_the_group_it_leaves_out() {
    let app = Importing::start().await;
    let running = &app.running;
    let movements = [
        ("20-03", "COMPRA 1234 LOJA AZUL", -100),
        ("19-03", "COMPRA 9876 LOJA AZUL", -200),
        ("18-02", "COMPRA 5521 LOJA AZUL", -300),
        ("17-02", "COMPRA LOJA AZUL", -400),
        ("16-02", "COMPRA 5521 LOJA AZUL", 50),
        ("15-02", "OUTRA", -1),
    ];
    import(&app, &movements).await;
    let group = &groups(running, "direction=out").await[0];
    assert_eq!(group["transaction_count"], 4);
    let all = json!({ "group_id": group["group_id"], "direction": "out" });
    let march = json!({ "group_id": group["group_id"], "direction": "out", "from": "2026-03",
                        "to": "2026-03", "account_id": app.account });
    let nobody = json!({ "group_id": NOBODY, "direction": "out" });
    let rule = |text: &str, direction: &str| json!({ "text": text, "direction": direction });
    let left_out = async |mut rule: Value, group: &Value| {
        rule["group"] = group.clone();
        let preview = running.post(RULE_PREVIEW, &rule).await;
        preview.assert_status_ok();
        body(&preview)["group_left_out_count"].clone()
    };
    for (text, direction, of_all, of_march) in [
        ("LOJA AZUL", "out", 0, 0),
        ("loja azul", "both", 0, 0),
        ("LOJA AZUL", "in", 4, 2),
        ("COMPRA LOJA AZUL", "out", 3, 2),
        ("1234 LOJA", "out", 3, 1),
        ("OUTRA", "out", 4, 2),
    ] {
        assert_eq!(
            left_out(rule(text, direction), &all).await,
            of_all,
            "{text}"
        );
        let told = left_out(rule(text, direction), &march).await;
        assert_eq!(told, of_march, "{text}");
    }
    // Without a group nothing is said, and one that is gone is told so.
    let alone = running.post(RULE_PREVIEW, &rule("LOJA AZUL", "out")).await;
    assert!(body(&alone).get("group_left_out_count").is_none());
    let mut gone = rule("LOJA AZUL", "out");
    gone["group"] = nobody;
    gone["category_id"] = category(running, "Compras").await;
    let rules = body(&running.get(RULES).await)["total_count"].clone();
    for route in [RULE_PREVIEW, RULES] {
        let refused = running.post(route, &gone).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }
    assert_eq!(body(&running.get(RULES).await)["total_count"], rules);
    for wrong in [
        json!({}),
        json!({ "group_id": group["group_id"] }),
        json!({ "group_id": "LOJA", "direction": "out" }),
        json!({ "group_id": group["group_id"], "direction": "both" }),
        json!({ "group_id": group["group_id"], "direction": "out", "from": "2026" }),
        json!({ "group_id": group["group_id"], "direction": "out", "name": "LOJA" }),
        Value::Null,
    ] {
        let mut asked = gone.clone();
        asked["group"] = wrong;
        for route in [RULE_PREVIEW, RULES] {
            let refused = running.post(route, &asked).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
        }
    }

    // One by hand and one that an older rule decides stay out too.
    let one = &list(running, group, "direction=out").await[0];
    let by_hand = json!({ "category_id": category(running, "Saúde").await });
    let address = category_of(one["id"].as_str().unwrap());
    running.put(&address, &by_hand).await.assert_status_ok();
    let create = async |text: &str, group: Option<&Value>| {
        let mut rule = rule(text, "out");
        rule["category_id"] = category(running, "Compras").await;
        if let Some(group) = group {
            rule["group"] = group.clone();
        }
        let created = running.post(RULES, &rule).await;
        created.assert_status(StatusCode::CREATED);
        body(&created)
    };
    let older = create("9876 LOJA", None).await;
    assert!(older.get("group_left_out_count").is_none());
    assert_eq!(left_out(rule("LOJA AZUL", "out"), &all).await, 2);
    let created = create("LOJA AZUL", Some(&all)).await;
    assert_eq!(created["group_left_out_count"], 2);
    assert_eq!(created["changed_count"], 2);
    // Sent back to "Por categorizar", a movement is open to the next rule. An
    // earlier version kept it as set by hand, and it is open all the same.
    let back = json!({ "category_id": category(running, "Por categorizar").await });
    running.put(&address, &back).await.assert_status_ok();
    for source in ["default", "manual"] {
        let changed = app.store().execute(
            "UPDATE category_assignments SET source = ?1 WHERE transaction_id = ?2",
            [source, one["id"].as_str().unwrap()],
        );
        assert_eq!(changed.unwrap(), 1);
        // The rule made before has it, so a new one takes none.
        assert_eq!(
            left_out(rule("1234 LOJA", "out"), &all).await,
            4,
            "{source}"
        );
        let mut change = rule("LOJA AZUL", "out");
        change["rule_id"] = older["rule"]["id"].clone();
        assert_eq!(left_out(change, &all).await, 0, "{source}");
    }
    running.put(&address, &by_hand).await.assert_status_ok();
    // As a change of the older rule, at its age, only the one by hand does.
    let mut change = rule("LOJA AZUL", "out");
    change["rule_id"] = older["rule"]["id"].clone();
    assert_eq!(left_out(change, &all).await, 1);
}

// QA of cycle 10, findings 1 and 2, as they were found.
#[tokio::test]
async fn s006_ac7_the_text_proposed_takes_the_whole_group_and_not_every_purchase() {
    let app = Importing::start().await;
    let running = &app.running;
    let movements = [
        // The newest one has no number.
        ("28-03", "COMPRA LOJA VERDE", -10),
        ("27-03", "COMPRA 1234 LOJA VERDE", -20),
        ("26-03", "COMPRA 9876 LOJA VERDE", -30),
        ("25-03", "COMPRA 5521 LOJA VERDE", -40),
        // Fewer than four digits.
        ("24-03", "COMPRA 77 LOJA AZUL", -500),
        ("23-03", "COMPRA 78 LOJA AZUL", -600),
        // Three letters, with a number that changes on each side: never alone.
        ("22-03", "COMPRA 4821 BAR 12", -7_000),
        ("21-03", "COMPRA 4822 BAR 13", -8_000),
        ("20-03", "COMPRA 1214 OFICINA INVENTADA", -9),
        ("19-03", "COMPRA 1215 FLORISTA INVENTADA", -8),
        ("18-03", "MERCADO INVENTADO", -7),
    ];
    import(&app, &movements).await;
    let all = groups(running, "direction=out").await;
    let texts: Vec<_> = all.iter().map(|one| &one["rule_text"]).collect();
    let expected = [
        "COMPRA 4821 BAR 12",
        "LOJA AZUL",
        "LOJA VERDE",
        "OFICINA INVENTADA",
        "FLORISTA INVENTADA",
        "MERCADO INVENTADO",
    ];
    assert_eq!(texts, expected);
    let id = category(running, "Compras").await;
    for group in &all {
        let rule = json!({
            "text": group["rule_text"], "direction": "out", "category_id": id,
            "group": { "group_id": group["group_id"], "direction": "out" }
        });
        let created = running.post(RULES, &rule).await;
        created.assert_status(StatusCode::CREATED);
        let created = body(&created);
        let left_out = u64::from(group["name"] == "COMPRA BAR");
        assert_eq!(created["group_left_out_count"], left_out);
        let count = group["transaction_count"].as_u64().unwrap();
        assert_eq!(created["changed_count"], count - left_out);
    }
    // The text does not depend on what is in sight.
    let march = groups(running, "direction=out&from=2026-03&to=2026-03").await;
    let again: Vec<_> = march.iter().map(|one| &one["rule_text"]).collect();
    assert_eq!(again, expected);
}

// QA of cycle 10, finding 2: the same good sense from one movement (SP-006,
// Behavior 1a), when its number is too short to end the name of the operation.
#[tokio::test]
async fn s003_ac2_a_short_number_does_not_make_a_rule_for_every_purchase() {
    let app = Importing::start().await;
    let movements = [
        ("24-03", "COMPRA 77 LOJA AZUL", -500),
        ("23-03", "COMPRA 78 LOJA AZUL", -600),
        ("22-03", "COMPRA 1214 OFICINA INVENTADA", -9),
        ("22-03", "COMPRA 1215 FLORISTA INVENTADA", -9),
        ("22-03", "COMPRA 1216 TALHO INVENTADO", -9),
        // The number of a shop, and its city: the name comes before.
        ("21-03", "LOJA CENTRAL 12 LISBOA", -8),
        ("21-03", "CAFE 12 COIMBRA", -8),
        ("21-03", "COMPRA 12 GAP", -8),
        ("20-03", "PAGAMENTO 3 NOSSA CASINHA", 90),
        ("19-03", "MERCADO INVENTADO", -7),
        ("18-03", "CAFE LISBOA", -7),
        ("17-03", "FLORES LISBOA", -7),
        ("16-03", "PADARIA LISBOA", -7),
    ];
    import(&app, &movements).await;
    let running = &app.running;
    let input = json!({ "category_id": category(running, "Compras").await });
    let page = get(running, TRANSACTIONS).await;
    for (description, expected, others) in [
        ("COMPRA 77 LOJA AZUL", "LOJA AZUL", 1),
        ("LOJA CENTRAL 12 LISBOA", "LOJA CENTRAL", 0),
        ("CAFE 12 COIMBRA", "CAFE", 1),
        // Three letters: neither alone nor the operation in its place.
        ("COMPRA 12 GAP", "COMPRA 12 GAP", 0),
        // The only one of money in: of equal parts, the longer.
        ("PAGAMENTO 3 NOSSA CASINHA", "NOSSA CASINHA", 0),
        ("COMPRA 1214 OFICINA INVENTADA", "OFICINA INVENTADA", 0),
    ] {
        let mut items = page["items"].as_array().unwrap().iter();
        let found = items.find(|one| one["description"] == description);
        let address = category_of(found.unwrap()["id"].as_str().unwrap());
        let proposal = body(&running.put(&address, &input).await)["rule_proposal"].clone();
        assert_eq!(proposal["text"], expected);
        assert_eq!(proposal["preview"]["match_count"], others, "{description}");
    }
}
