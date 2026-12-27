//! S-004/AC-1 to AC-6 and AC-11 (API side): the categories created, changed
//! and deleted. Invented names.

use axum::http::StatusCode;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::body;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::RULES;
use crate::sp006_rules::{Teaching, FUEL, LEISURE, UNCATEGORIZED};
use crate::sp010_contract::{rule_address, NOBODY};
use crate::sp010_rules::{GROCERIES, HEALTH};
use crate::sp020_contract::{category_address, CATEGORIES};

const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

impl Teaching {
    pub async fn create_category(&self, input: &Value) -> Value {
        let answer = self.app.running.post(CATEGORIES, input).await;
        answer.assert_status(StatusCode::CREATED);
        body(&answer)
    }

    pub async fn change_category(&self, name: &str, change: &Value) -> Value {
        let address = category_address(&self.category(name).await);
        let answer = self.app.running.patch(&address, change).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn delete_category(&self, name: &str, receiver: &str) -> Value {
        self.delete_category_and(name, receiver, "").await
    }

    /// With `&rules=…`, or nothing.
    pub async fn delete_category_and(&self, name: &str, receiver: &str, rules: &str) -> Value {
        let address = category_address(&self.category(name).await);
        let receiver = self.category(receiver).await;
        let answer = self
            .app
            .running
            .delete(&format!("{address}?move_to={receiver}{rules}"))
            .await;
        answer.assert_status_ok();
        body(&answer)
    }

    async fn listed(&self, name: &str) -> Value {
        let id = self.category(name).await;
        let all = self.get(CATEGORIES).await;
        let mut all = all.as_array().unwrap().iter();
        all.find(|one| one["id"] == json!(id)).unwrap().clone()
    }

    /// Every category, rule and movement, and the figures.
    async fn everything(&self) -> Value {
        let (rules, movements) = self.seen().await;
        json!([
            self.get(CATEGORIES).await,
            rules,
            movements,
            self.get(SUMMARY).await
        ])
    }

    async fn figures(&self, names: &[&str]) -> Vec<Value> {
        let summary = self.get(SUMMARY).await;
        names.iter().map(|name| summary[*name].clone()).collect()
    }
}

// S-004/AC-1
#[tokio::test]
async fn s004_ac1_every_category_is_listed_with_its_kind_its_mark_and_its_count() {
    let app = Teaching::with(&[("COMPRA LIDL", -100), ("LOJA", -100), ("OUTRA", 5)]).await;
    let starting: Value =
        serde_json::from_str(include_str!("../../starting_data/starting-data.pt-PT.json")).unwrap();
    let starting = starting["categories"].as_array().unwrap();
    let listed = app.get(CATEGORIES).await;
    assert_eq!(listed.as_array().unwrap().len(), starting.len());
    for expected in starting {
        let name = expected["name"].as_str().unwrap();
        let category = app.listed(name).await;
        assert_eq!(category["kind"], expected["kind"], "{name}");
        let marked = expected["fixed_commitment"].as_bool().unwrap_or(false);
        assert_eq!(category["fixed_commitment"], marked, "{name}");
        assert_eq!(category["is_system"], name == UNCATEGORIZED);
        let count = match name {
            GROCERIES => 1,
            UNCATEGORIZED => 2,
            _ => 0,
        };
        assert_eq!(category["transaction_count"], count, "{name}");
    }
}

// S-004/AC-2
#[tokio::test]
async fn s004_ac2_a_category_created_is_used_like_any_other() {
    let app = Teaching::with(&[("CLUBE A", -100), ("CLUBE B", -200)]).await;
    let before = app.get(CATEGORIES).await.as_array().unwrap().len();
    let input = json!({ "name": "  Ginásio\u{200B}  e desporto ", "kind": "spending",
                        "fixed_commitment": true });
    let created = app.create_category(&input).await;
    assert_eq!(
        created,
        json!({ "id": created["id"], "name": "Ginásio e desporto", "kind": "spending",
                "fixed_commitment": true, "is_system": false,
                "transaction_count": 0, "rule_count": 0 })
    );
    assert_eq!(app.listed("Ginásio e desporto").await, created);
    app.correct("CLUBE A", "Ginásio e desporto").await;
    app.teach("CLUBE", "out", "Ginásio e desporto").await;
    app.assert_states(&[
        ("CLUBE A", "Ginásio e desporto", "manual"),
        ("CLUBE B", "Ginásio e desporto", "rule"),
    ])
    .await;
    let figures = app.figures(&["fixed_commitments_cents"]).await;
    assert_eq!(figures, [json!(300)]);

    for (kind, name) in [
        ("income", "Rendas recebidas"),
        ("internal_transfer", "Poupança"),
    ] {
        let created = app
            .create_category(&json!({ "name": name, "kind": kind }))
            .await;
        assert_eq!(created["kind"], kind);
        assert_eq!(created["fixed_commitment"], false);
    }
    // Taken, whatever the case, the accents and what cannot be seen.
    let all = app.everything().await;
    for name in [
        "GINASIO e  Desporto",
        "Gin\u{200B}a\u{301}sio e desporto",
        "por categorizar",
        "supermercado",
    ] {
        let input = json!({ "name": name, "kind": "income" });
        let refused = app.app.running.post(CATEGORIES, &input).await;
        assert_problem(&refused, StatusCode::CONFLICT, "name_taken");
    }
    assert_eq!(app.everything().await, all);
    assert_eq!(all[0].as_array().unwrap().len(), before + 3);
}

// S-004/AC-3
#[tokio::test]
async fn s004_ac3_a_new_name_shows_in_every_movement_rule_and_report() {
    let app = Teaching::with(&[("COMPRA LIDL", -100), ("LOJA", -300)]).await;
    app.correct("LOJA", GROCERIES).await;
    let mut expected = app.everything().await;
    let id = app.category(GROCERIES).await;
    let changed = app
        .change_category(GROCERIES, &json!({ "name": " Mercearia " }))
        .await;
    assert_eq!(changed["name"], "Mercearia");
    assert_eq!(changed["id"], json!(id));
    assert_eq!(changed["transaction_count"], 2);
    let rules = changed["rule_count"].as_u64().unwrap();
    assert!(rules > 0);

    // The same as before, with the name in place of the other.
    let text = expected
        .to_string()
        .replace("\"Supermercado\"", "\"Mercearia\"");
    expected = serde_json::from_str(&text).unwrap();
    let by_name = |all: &mut Value| {
        let categories = all[0].as_array_mut().unwrap();
        categories.sort_by_key(|one| one["id"].to_string());
    };
    let mut now = app.everything().await;
    by_name(&mut now);
    by_name(&mut expected);
    assert_eq!(now, expected);
    assert_eq!(now.to_string().matches("Supermercado").count(), 0);

    // The uncategorized one too, and one can take its own name again.
    let change = json!({ "name": "A rever" });
    let renamed = app.change_category(UNCATEGORIZED, &change).await;
    assert_eq!(renamed["name"], "A rever");
    assert_eq!(renamed["is_system"], true);
    let same = json!({ "name": "MERCEÁRIA" });
    assert_eq!(
        app.change_category("Mercearia", &same).await["name"],
        "MERCEÁRIA"
    );
    // The old name is free, and a taken one is refused.
    app.create_category(&json!({ "name": GROCERIES, "kind": "spending" }))
        .await;
    let before = app.everything().await;
    let taken = json!({ "name": "supermercado", "kind": "income" });
    let refused = app.app.running.patch(&category_address(&id), &taken).await;
    assert_problem(&refused, StatusCode::CONFLICT, "name_taken");
    assert_eq!(app.everything().await, before);
}

// S-004/AC-4
#[tokio::test]
async fn s004_ac4_the_mark_moves_the_category_between_the_two_parts_of_spending() {
    let app = Teaching::with(&[("COMPRA LIDL", -100), ("LOJA", -300), ("SALARIO", 900)]).await;
    app.correct("LOJA", HEALTH).await;
    let parts = [
        "fixed_commitments_cents",
        "other_spending_cents",
        "spending_cents",
    ];
    assert_eq!(app.figures(&parts).await, [0, 400, 400].map(|it| json!(it)));
    for (mark, expected) in [(true, [300, 100, 400]), (false, [0, 400, 400])] {
        let change = json!({ "fixed_commitment": mark });
        let changed = app.change_category(HEALTH, &change).await;
        assert_eq!(changed["fixed_commitment"], mark);
        assert_eq!(app.figures(&parts).await, expected.map(|it| json!(it)));
    }
    let before = app.everything().await;
    for name in [
        "Salário",
        "Transferência entre contas próprias",
        UNCATEGORIZED,
    ] {
        let address = category_address(&app.category(name).await);
        let mark = json!({ "fixed_commitment": true });
        let refused = app.app.running.patch(&address, &mark).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
        // Which it already is.
        app.change_category(name, &json!({ "fixed_commitment": false }))
            .await;
        app.change_category(name, &json!({})).await;
    }
    assert_eq!(app.everything().await, before);
}

/// Two rules for leisure, one movement of each and one set by hand. A rule
/// that is older than both also matches all of them, but for the first.
async fn to_be_deleted() -> Teaching {
    let app = Teaching::with(&[
        ("CLUBE UM", -100),
        ("CLUBE LOJA DOIS", -200),
        ("SARAU LOJA", -300),
        ("LIVRO LOJA", -400),
        ("OUTRA COISA", -500),
    ])
    .await;
    app.taught("CLUBE", LEISURE).await;
    app.taught("SARAU", LEISURE).await;
    app.correct("LIVRO LOJA", LEISURE).await;
    // Newer: it matches three of them and decides none.
    app.taught("LOJA", FUEL).await;
    app
}

// S-004/AC-5
#[tokio::test]
async fn s004_ac5_all_that_a_deleted_category_has_goes_to_the_one_chosen() {
    for (receiver, rules, by_hand) in [
        (HEALTH, "&rules=delete", "manual"),
        (UNCATEGORIZED, "&rules=delete", "default"),
        // No rule gives it, whatever is asked.
        (UNCATEGORIZED, "&rules=move", "default"),
        (UNCATEGORIZED, "", "default"),
    ] {
        let app = to_be_deleted().await;
        let id = app.category(LEISURE).await;
        let of_category = app.get(&format!("{RULES}?category_id={id}")).await;
        let of_category = of_category["items"].as_array().unwrap().clone();
        let own: Vec<_> = of_category
            .iter()
            .filter(|rule| rule["origin"] == "own")
            .map(|rule| (rule["text"].as_str().unwrap(), &rule["decided_count"]))
            .collect();
        assert_eq!(own, [("CLUBE", &json!(2)), ("SARAU", &json!(1))]);
        let mut left = app.rules().await;
        left.retain(|rule| rule["category_id"] != json!(id));

        let answer = app.delete_category_and(LEISURE, receiver, rules).await;
        assert_eq!(
            answer,
            json!({ "moved_transactions": 4, "moved_rules": 0,
                    "deleted_rules": of_category })
        );
        // Not to the category of "LOJA", which matches three of them.
        app.assert_states(&[
            ("CLUBE UM", receiver, "default"),
            ("CLUBE LOJA DOIS", receiver, "default"),
            ("SARAU LOJA", receiver, "default"),
            ("LIVRO LOJA", receiver, by_hand),
            ("OUTRA COISA", UNCATEGORIZED, "default"),
        ])
        .await;
        assert_eq!(app.rules().await, left);
        let names = app.get(CATEGORIES).await.to_string();
        assert!(!names.contains(LEISURE) && !names.contains(&id));
        assert_eq!(app.figures(&["spending_cents"]).await, [json!(1_500)]);

        // From then on no rule decides them, so a later one takes them.
        app.taught("LIVRO", FUEL).await;
        app.taught("CLUBE", FUEL).await;
        let by_hand = match by_hand {
            "manual" => (HEALTH, "manual"),
            _ => (FUEL, "rule"),
        };
        app.assert_states(&[
            ("CLUBE UM", FUEL, "rule"),
            ("CLUBE LOJA DOIS", FUEL, "rule"),
            ("SARAU LOJA", receiver, "default"),
            ("LIVRO LOJA", by_hand.0, by_hand.1),
        ])
        .await;
        // Its name is free, and it is not the one deleted.
        let again = json!({ "name": LEISURE, "kind": "income" });
        let again = app.create_category(&again).await;
        assert_ne!(again["id"], json!(id));
        assert_eq!(again["transaction_count"], 0);
    }
}

// S-004/AC-5, QA of cycle 09, finding 4: joined to another one, its rules go on
// deciding what they decided, at the age they had, also in the next import.
#[tokio::test]
async fn s004_ac5_the_rules_of_a_joined_category_go_with_its_movements() {
    for rules in ["", "&rules=move"] {
        let app = to_be_deleted().await;
        let (from, to) = (app.category(LEISURE).await, app.category(HEALTH).await);
        let mut expected = app.rules().await;
        let mut moved = 0;
        for rule in &mut expected {
            if rule["category_id"] == json!(from) {
                rule["category_id"] = json!(to);
                rule["category_name"] = json!(HEALTH);
                moved += 1;
            }
        }
        // Starting ones too.
        assert!(moved > 2);
        let answer = app.delete_category_and(LEISURE, HEALTH, rules).await;
        assert_eq!(
            answer,
            json!({ "moved_transactions": 4, "moved_rules": moved, "deleted_rules": [] })
        );
        assert_eq!(app.rules().await, expected);
        app.assert_states(&[
            ("CLUBE UM", HEALTH, "rule"),
            ("CLUBE LOJA DOIS", HEALTH, "rule"),
            ("SARAU LOJA", HEALTH, "rule"),
            ("LIVRO LOJA", HEALTH, "manual"),
            ("OUTRA COISA", UNCATEGORIZED, "default"),
        ])
        .await;
        // "LOJA" is newer than "CLUBE", and still is.
        app.import("06-04-2026", &[("CLUBE LOJA NOVO", -100)]).await;
        app.assert_states(&[("CLUBE LOJA NOVO", HEALTH, "rule")])
            .await;
        assert!(!app.get(CATEGORIES).await.to_string().contains(LEISURE));
    }
}

// S-004/AC-5: without movements and rules there is nothing to move.
#[tokio::test]
async fn s004_ac5_an_empty_category_is_deleted_alone() {
    let app = Teaching::with(&[("LOJA", -100)]).await;
    let before = app.everything().await;
    app.create_category(&json!({ "name": "Vazia", "kind": "income" }))
        .await;
    let answer = app.delete_category("Vazia", GROCERIES).await;
    assert_eq!(
        answer,
        json!({ "moved_transactions": 0, "moved_rules": 0, "deleted_rules": [] })
    );
    assert_eq!(app.everything().await, before);
}

// S-004/AC-6
#[tokio::test]
async fn s004_ac6_the_uncategorized_category_keeps_its_kind_and_stays() {
    let app = Teaching::with(&[("LOJA", -100)]).await;
    app.change_category(UNCATEGORIZED, &json!({ "name": "A rever" }))
        .await;
    let before = app.everything().await;
    let address = category_address(&app.category("A rever").await);
    let receiver = app.category(HEALTH).await;
    let running = &app.app.running;
    for change in [
        json!({ "kind": "spending" }),
        json!({ "kind": "income", "name": "Outra" }),
        json!({ "kind": "spending", "fixed_commitment": true }),
    ] {
        let refused = running.patch(&address, &change).await;
        assert_problem(&refused, StatusCode::CONFLICT, "category_protected");
    }
    let deletion = format!("{address}?move_to={receiver}");
    let refused = running.delete(&deletion).await;
    assert_problem(&refused, StatusCode::CONFLICT, "category_protected");
    assert_eq!(app.everything().await, before);
}

const KIND_FIGURES: [&str; 6] = [
    "income_cents",
    "spending_cents",
    "balance_cents",
    "fixed_commitments_cents",
    "other_spending_cents",
    "internal_transfers",
];

// S-004/AC-11, for a starting category and one of her own.
#[tokio::test]
async fn s004_ac11_a_new_kind_counts_everywhere_and_moves_nothing() {
    let nothing = json!({ "transaction_count": 0, "in_cents": 0, "out_cents": 0 });
    let transfer = json!({ "transaction_count": 2, "in_cents": 700, "out_cents": 200 });
    for name in ["Outras receitas", "Quotas"] {
        let app = Teaching::with(&[("CLUBE A", 700), ("CLUBE B", -200), ("OUTRA", -50)]).await;
        if name == "Quotas" {
            app.create_category(&json!({ "name": name, "kind": "income" }))
                .await;
        }
        app.correct("CLUBE A", name).await;
        app.taught("CLUBE", name).await;
        let movements = |all: Value| {
            let items = all["items"].as_array().unwrap().clone().into_iter();
            let mut items: Vec<_> = items.collect();
            for item in &mut items {
                item.as_object_mut().unwrap().remove("category_kind");
            }
            items
        };
        let (rules, before) = app.seen().await;
        let before = movements(before);
        for (kind, mark, figures) in [
            (
                "internal_transfer",
                false,
                json!([0, 50, -50, 0, 50, transfer]),
            ),
            ("spending", true, json!([0, -450, 450, -500, 50, nothing])),
            ("income", false, json!([500, 50, 450, 0, 50, nothing])),
        ] {
            let change = json!({ "kind": kind });
            let changed = app.change_category(name, &change).await;
            assert_eq!(changed["kind"], kind);
            // Also the mark of the kind before is gone.
            assert_eq!(changed["fixed_commitment"], false);
            assert_eq!(changed["transaction_count"], 2);
            if mark {
                app.change_category(name, &json!({ "fixed_commitment": true }))
                    .await;
            }
            assert_eq!(json!(app.figures(&KIND_FIGURES).await), figures, "{kind}");
            let (rules_now, now) = app.seen().await;
            assert_eq!(rules_now, rules);
            assert_eq!(movements(now), before);
        }
        // Together with the mark, and back.
        let marked = json!({ "kind": "spending", "fixed_commitment": true });
        let changed = app.change_category(name, &marked).await;
        assert_eq!(changed["fixed_commitment"], true);
        // The kind it has takes nothing away.
        let same = app
            .change_category(name, &json!({ "kind": "spending" }))
            .await;
        assert_eq!(same["fixed_commitment"], true);
    }
}

#[tokio::test]
async fn sp008_what_does_not_exist_or_is_of_another_owner_stays_as_it_is() {
    let app = Teaching::with(&[("LOJA", -100)]).await;
    app.app
        .store()
        .execute_batch(
            "INSERT INTO categories
                 VALUES ('00000000-0000-4000-8000-0000000000c2', 'second', 'Dela', 'dela',
                         'spending', 1, 0);
             INSERT INTO rules
                 VALUES ('r2', 'second', 'LOJA', 'loja', 'both',
                         '00000000-0000-4000-8000-0000000000c2', 'own', 1, 'now');",
        )
        .unwrap();
    let theirs = "00000000-0000-4000-8000-0000000000c2";
    let before = app.everything().await;
    let running = &app.app.running;
    let mine = app.category(LEISURE).await;
    for unknown in [theirs, NOBODY] {
        let address = category_address(unknown);
        let change = json!({ "name": "Nova", "kind": "income" });
        let refused = running.patch(&address, &change).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
        let refused = running.delete(&format!("{address}?move_to={mine}")).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }
    // Nowhere to move to: nobody has it, another has it, or it is the same.
    for receiver in [theirs, NOBODY, &mine] {
        let address = format!("{}?move_to={receiver}", category_address(&mine));
        let refused = running.delete(&address).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
    assert_eq!(app.everything().await, before);
    // A name is unique for one owner only.
    app.create_category(&json!({ "name": "Dela", "kind": "income" }))
        .await;
    let left: (String, bool, u32) = app
        .app
        .store()
        .query_row(
            "SELECT name, fixed_commitment, (SELECT count(*) FROM rules WHERE owner_id = 'second')
             FROM categories WHERE owner_id = 'second'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(left, ("Dela".into(), true, 1));
}

// Behavior 3: one unit of work.
#[tokio::test]
async fn s004_ac5_a_failure_in_the_middle_changes_nothing() {
    let app = to_be_deleted().await;
    let before = app.everything().await;
    let address = category_address(&app.category(LEISURE).await);
    let receiver = app.category(HEALTH).await;
    for (breaking, rules) in [
        ("UPDATE ON category_assignments", "delete"),
        ("DELETE ON rules", "delete"),
        ("DELETE ON categories", "delete"),
        ("UPDATE ON category_assignments", "move"),
        ("UPDATE ON rules", "move"),
        ("DELETE ON categories", "move"),
    ] {
        let address = format!("{address}?move_to={receiver}&rules={rules}");
        app.app
            .store()
            .execute_batch(&format!(
                "CREATE TRIGGER breaks AFTER {breaking}
                 BEGIN SELECT RAISE(FAIL, 'provoked'); END;"
            ))
            .unwrap();
        let failed = app.app.running.delete(&address).await;
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        assert_problem(&failed, status, "unexpected_error");
        assert_eq!(app.everything().await, before, "{breaking}");
        app.app
            .store()
            .execute_batch("DROP TRIGGER breaks")
            .unwrap();
    }
}

// The list behind each part of the summary follows a new mark and a new kind.
#[tokio::test]
async fn s004_ac4_ac11_the_list_behind_a_figure_follows_the_category() {
    let app = Teaching::with(&[("LOJA", -300), ("OUTRA", -50)]).await;
    app.correct("LOJA", HEALTH).await;
    for (change, fixed, transfers) in [
        (json!({ "fixed_commitment": true }), -300, 0),
        (json!({ "kind": "internal_transfer" }), 0, -300),
    ] {
        app.change_category(HEALTH, &change).await;
        for (filter, sum) in [
            ("fixed_commitment=true", fixed),
            ("counted_as=internal_transfer", transfers),
        ] {
            let list = app.get(&format!("{TRANSACTIONS}?{filter}")).await;
            assert_eq!(list["sum_cents"], sum, "{change} {filter}");
        }
    }
}

// SP-001/TC-6 for the three events: identifiers and counts, nothing else.
#[cfg(unix)]
#[test]
fn sp008_the_log_of_the_three_operations_has_no_name() {
    use crate::process::{data_folder, logged, RunningProcess};
    use bank_classifier::testing::statements::Statement;

    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    let file = Statement::checking()
        .movement("05-03-2026", "MARCADOR DA LOJA", -100)
        .exported();
    process.import(&account, &file);
    let send = |method: &str, address: &str, body: &Value| process.send_json(method, address, body);
    let input = json!({ "name": "SEGREDO UM", "kind": "spending" });
    let (status, created) = send("POST", CATEGORIES, &input);
    assert_eq!(status, 201);
    let id = created["id"].as_str().unwrap();
    assert_eq!(send("POST", CATEGORIES, &input).0, 409);
    let address = category_address(id);
    let change = json!({ "name": "SEGREDO DOIS" });
    assert_eq!(send("PATCH", &address, &change).0, 200);
    let rule = json!({ "text": "MARCADOR", "direction": "out", "category_id": id });
    let (_, taught) = send("POST", RULES, &rule);
    assert_eq!(taught["changed_count"], 1);
    let (_, categories) = send("GET", CATEGORIES, &Value::Null);
    let mut all = categories.as_array().unwrap().iter();
    let receiver = all.find(|one| one["kind"] == "uncategorized").unwrap()["id"].clone();
    let deletion = format!("{address}?move_to={}", receiver.as_str().unwrap());
    let (status, deleted) = send("DELETE", &deletion, &Value::Null);
    assert_eq!((status, &deleted["moved_transactions"]), (200, &json!(1)));
    let rule = rule_address(taught["rule"]["id"].as_str().unwrap());
    assert_eq!(send("DELETE", &rule, &Value::Null).0, 404);

    let output = process.stop("INT");
    assert!(output.stderr.is_empty());
    let written = String::from_utf8(output.stdout.clone()).unwrap();
    for secret in ["SEGREDO", "segredo", "MARCADOR", "marcador"] {
        assert!(!written.contains(secret), "{secret:?} was written");
    }
    let lines = logged(&output.stdout);
    for (event, mut expected) in [
        ("category_created", json!({ "category_id": id })),
        ("category_changed", json!({ "category_id": id })),
        (
            "category_deleted",
            json!({ "category_id": id, "moved_count": 1,
                    "moved_rule_count": 0, "deleted_rule_count": 1 }),
        ),
    ] {
        let mut found = lines.iter().filter(|line| line["event"] == event);
        let mut line = found.next().unwrap().clone();
        assert!(found.next().is_none(), "{event} twice");
        let duration = line.as_object_mut().unwrap().remove("duration_ms");
        assert!(duration.unwrap().is_u64());
        expected["event"] = json!(event);
        assert_eq!(line, expected);
    }
}
