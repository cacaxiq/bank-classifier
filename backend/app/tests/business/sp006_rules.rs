//! S-003/AC-1 to AC-11 (API side), SP-006/TC-1 (the list) and TC-4: a category
//! corrected by hand and the rule made from it. Invented names.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::process::{data_folder, RunningProcess};
use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, Importing};
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::{category_of, RULES, RULE_PREVIEW};

pub const GYM: &str = "COMPRA 4821 GINASIO FITUP PORTO";
pub const UNCATEGORIZED: &str = "Por categorizar";
pub const LEISURE: &str = "Lazer e cultura";
pub const FUEL: &str = "Transportes e combustível";

/// The application with movements imported, all on the same day.
pub struct Teaching {
    pub app: Importing,
}

impl Teaching {
    pub async fn with(movements: &[(&str, i64)]) -> Self {
        let teaching = Teaching {
            app: Importing::start().await,
        };
        if !movements.is_empty() {
            teaching.import("05-03-2026", movements).await;
        }
        teaching
    }

    pub async fn import(&self, date: &str, movements: &[(&str, i64)]) {
        let file = movements
            .iter()
            .fold(Statement::checking(), |file, (description, cents)| {
                file.movement(date, description, *cents)
            });
        self.app.import_as_proposed(file.exported()).await;
    }

    pub async fn get(&self, address: &str) -> Value {
        let answer = self.app.running.get(address).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn category(&self, name: &str) -> String {
        let categories = self.get("/api/categories").await;
        let mut all = categories.as_array().unwrap().iter();
        let found = all.find(|category| category["name"] == name).unwrap();
        found["id"].as_str().unwrap().to_string()
    }

    /// The first transaction with this description.
    pub async fn transaction(&self, description: &str) -> Value {
        let page = self.get(&format!("{TRANSACTIONS}?limit=200")).await;
        let mut items = page["items"].as_array().unwrap().iter();
        let found = items.find(|item| item["description"] == description);
        found.unwrap().clone()
    }

    /// The name of its category and what decided it.
    pub async fn state(&self, description: &str) -> (String, String) {
        let transaction = self.transaction(description).await;
        let text = |name: &str| transaction[name].as_str().unwrap().to_string();
        (text("category_name"), text("source"))
    }

    pub async fn correct(&self, description: &str, category: &str) -> Value {
        let id = self.transaction(description).await["id"].clone();
        let input = json!({ "category_id": self.category(category).await });
        let address = category_of(id.as_str().unwrap());
        let answer = self.app.running.put(&address, &input).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn preview(&self, text: &str, direction: &str) -> Value {
        let input = json!({ "text": text, "direction": direction });
        let answer = self.app.running.post(RULE_PREVIEW, &input).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn teach(&self, text: &str, direction: &str, category: &str) -> Value {
        let input = json!({
            "text": text,
            "direction": direction,
            "category_id": self.category(category).await
        });
        let answer = self.app.running.post(RULES, &input).await;
        answer.assert_status(StatusCode::CREATED);
        body(&answer)
    }

    /// The id of the starting rule with this text.
    pub fn rule_id(&self, text: &str) -> String {
        self.app
            .store()
            .query_row("SELECT id FROM rules WHERE text = ?1", [text], |row| {
                row.get(0)
            })
            .unwrap()
    }
}

pub fn state(category: &str, source: &str) -> (String, String) {
    (category.into(), source.into())
}

/// Each example is a description and how many have it.
pub fn preview_of(match_count: u32, examples: &[(&str, u32)], held_back: Value) -> Value {
    let applies_count: u32 = examples.iter().map(|(_, count)| count).sum();
    let examples: Vec<_> = examples
        .iter()
        .map(|(description, count)| json!({ "description": description, "count": count }))
        .collect();
    json!({
        "match_count": match_count, "applies_count": applies_count, "held_back": held_back,
        "examples": examples
    })
}

// S-003/AC-1
#[tokio::test]
async fn s003_ac1_a_corrected_category_shows_at_once_in_the_list_and_the_totals() {
    let app = Teaching::with(&[(GYM, -3_000), ("OUTRA LOJA", -500)]).await;
    let before = app.transaction(GYM).await;
    assert_eq!(before["category_name"], UNCATEGORIZED);
    let correction = app.correct(GYM, LEISURE).await;

    let mut expected = before.clone();
    expected["category_id"] = json!(app.category(LEISURE).await);
    expected["category_name"] = json!(LEISURE);
    expected["category_kind"] = json!("spending");
    expected["source"] = json!("manual");
    assert_eq!(correction["transaction"], expected);
    assert_eq!(app.transaction(GYM).await, expected);

    let summary = app.get(SUMMARY).await;
    let lines: Vec<_> = summary["spending_by_category"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| (&line["category_name"], &line["total_cents"]))
        .collect();
    assert_eq!(
        lines,
        [
            (&json!(LEISURE), &json!(3_000)),
            (&json!(UNCATEGORIZED), &json!(500))
        ]
    );
}

// Behavior 1: choosing the category it already has is a decision too, but for
// the uncategorized one, which protects nothing (S-003/AC-12).
#[tokio::test]
async fn sp006_the_same_category_chosen_again_is_set_by_hand() {
    let app = Teaching::with(&[("COMPRA CONTINENTE", -100), (GYM, -200)]).await;
    for (description, category, source) in [
        ("COMPRA CONTINENTE", "Supermercado", "manual"),
        (GYM, UNCATEGORIZED, "default"),
    ] {
        assert_eq!(app.state(description).await.0, category);
        app.correct(description, category).await;
        assert_eq!(app.state(description).await, state(category, source));
    }
}

// S-003/AC-2
#[tokio::test]
async fn s003_ac2_the_proposal_says_what_the_rule_would_match_and_take() {
    let app = Teaching::with(&[
        (GYM, -3_000),
        ("COMPRA 9977 Ginásio FitUp Porto", -3_000),
        ("COMPRA 1111 GINASIO FITUP LISBOA", -3_000),
        ("CONTINENTE COMBUSTIVEL MAIA", -4_000),
        ("CONTINENTE COMBUSTIVEL GAIA", -4_000),
    ])
    .await;
    let correction = app.correct(GYM, LEISURE).await;
    assert_eq!(
        correction["rule_proposal"],
        json!({
            "text": "GINASIO FITUP PORTO",
            "direction": "out",
            "preview": preview_of(1, &[("COMPRA 9977 Ginásio FitUp Porto", 1)], json!([]))
        })
    );
    // Shortened by the person.
    let shorter = app.preview("ginásio  fitup", "out").await;
    let examples = [
        ("COMPRA 1111 GINASIO FITUP LISBOA", 1),
        ("COMPRA 9977 Ginásio FitUp Porto", 1),
    ];
    assert_eq!(shorter, preview_of(2, &examples, json!([])));

    // An older rule decides: which one, its category and how many.
    let held_back = json!([{
        "rule_id": app.rule_id("CONTINENTE"),
        "text": "CONTINENTE",
        "category_id": app.category("Supermercado").await,
        "category_name": "Supermercado",
        "transaction_count": 2
    }]);
    let preview = app.preview("CONTINENTE COMBUSTIVEL", "both").await;
    assert_eq!(preview, preview_of(2, &[], held_back));
    assert_eq!(app.app.count("rules"), app.starting_rules(), "no rule made");
    let untouched = app.state("COMPRA 1111 GINASIO FITUP LISBOA").await;
    assert_eq!(untouched, state(UNCATEGORIZED, "default"));
}

impl Teaching {
    pub fn starting_rules(&self) -> u32 {
        self.app
            .store()
            .query_row(
                "SELECT count(*) FROM rules WHERE origin = 'starting'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }
}

// S-003/AC-3
#[tokio::test]
async fn s003_ac3_a_confirmed_rule_takes_the_other_matching_movements() {
    let app = Teaching::with(&[
        (GYM, -3_000),
        ("COMPRA 9977 Ginásio FitUp Porto", -3_000),
        ("GINASIO FITUP PORTO MENSALIDADE", -2_000),
        // An older rule matches this one too.
        ("CONTINENTE GINASIO FITUP PORTO", -1_000),
        ("COMPRA 1111 GINASIO FITUP LISBOA", -500),
    ])
    .await;
    app.correct(GYM, LEISURE).await;
    let outcome = app.teach(" GINASIO  FITUP PORTO ", "out", LEISURE).await;
    let rule = &outcome["rule"];
    assert!(rule["id"].as_str().is_some_and(|id| id.len() == 36));
    assert_eq!(
        outcome,
        json!({
            "rule": {
                "id": rule["id"],
                "text": "GINASIO FITUP PORTO",
                "direction": "out",
                "category_id": app.category(LEISURE).await,
                "category_name": LEISURE,
                "origin": "own",
                "sequence": app.starting_rules() + 1,
                "decided_count": 2
            },
            "changed_count": 2,
            "held_back": [{
                "rule_id": app.rule_id("CONTINENTE"),
                "text": "CONTINENTE",
                "category_id": app.category("Supermercado").await,
                "category_name": "Supermercado",
                "transaction_count": 1
            }]
        })
    );
    for (description, category, source) in [
        (GYM, LEISURE, "manual"),
        ("COMPRA 9977 Ginásio FitUp Porto", LEISURE, "rule"),
        ("GINASIO FITUP PORTO MENSALIDADE", LEISURE, "rule"),
        ("CONTINENTE GINASIO FITUP PORTO", "Supermercado", "rule"),
        ("COMPRA 1111 GINASIO FITUP LISBOA", UNCATEGORIZED, "default"),
    ] {
        assert_eq!(app.state(description).await, state(category, source));
    }
    // The same rule again changes nothing and is held back by the first.
    let again = app.teach("GINASIO FITUP PORTO", "out", "Compras").await;
    assert_eq!(again["changed_count"], 0);
    assert_eq!(again["rule"]["sequence"], app.starting_rules() + 2);
    assert_eq!(again["held_back"][1]["rule_id"], rule["id"]);
    assert_eq!(again["held_back"][1]["transaction_count"], 2);
}

// S-003/AC-4
#[tokio::test]
async fn s003_ac4_a_later_import_arrives_in_the_category_of_the_rule() {
    let app = Teaching::with(&[(GYM, -3_000)]).await;
    app.teach("GINASIO FITUP", "both", LEISURE).await;
    let later = [
        ("COMPRA 0001 Ginásio Fitup Braga", -3_000),
        ("CONTINENTE GINASIO FITUP", -100),
    ];
    app.import("05-04-2026", &later).await;
    assert_eq!(app.state(later[0].0).await, state(LEISURE, "rule"));
    assert_eq!(app.state(later[1].0).await, state("Supermercado", "rule"));
}

// S-003/AC-5
#[tokio::test]
async fn s003_ac5_without_confirming_only_the_one_movement_is_changed() {
    let other = "COMPRA 9977 GINASIO FITUP PORTO";
    let app = Teaching::with(&[(GYM, -3_000), (other, -3_000)]).await;
    app.correct(GYM, LEISURE).await;
    assert_eq!(app.state(other).await, state(UNCATEGORIZED, "default"));
    assert_eq!(app.app.count("rules"), app.starting_rules());
}

// S-003/AC-6, for the creation of a rule.
#[tokio::test]
async fn s003_ac6_what_was_set_by_hand_is_not_changed_by_a_rule() {
    let app = Teaching::with(&[(GYM, -3_000), ("COMPRA 9977 GINASIO FITUP PORTO", -1)]).await;
    app.correct(GYM, "Saúde").await;
    assert_eq!(app.preview("FITUP", "both").await["match_count"], 1);
    let outcome = app.teach("FITUP", "both", LEISURE).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(outcome["rule"]["decided_count"], 1);
    assert_eq!(app.state(GYM).await, state("Saúde", "manual"));
}

// S-003/AC-7: the older rule is a starting one.
#[tokio::test]
async fn s003_ac7_the_older_rule_wins_over_a_longer_text() {
    let app = Teaching::with(&[("COMPRA CONTINENTE COMBUSTIVEL MAIA", -4_000)]).await;
    app.teach("CONTINENTE COMBUSTIVEL", "both", FUEL).await;
    let imported = "COMPRA CONTINENTE COMBUSTIVEL GAIA";
    app.import("05-04-2026", &[(imported, -4_000)]).await;
    for description in ["COMPRA CONTINENTE COMBUSTIVEL MAIA", imported] {
        assert_eq!(app.state(description).await, state("Supermercado", "rule"));
    }
}

// S-003/AC-7: two rules of the person, in both orders of creation.
#[tokio::test]
async fn s003_ac7_the_order_of_creation_decides() {
    let general = ("MERCADINHO", "Supermercado");
    let specific = ("MERCADINHO COMBUSTIVEL", FUEL);
    for [older, newer] in [[general, specific], [specific, general]] {
        let existing = "COMPRA 0000 MERCADINHO COMBUSTIVEL MAIA";
        let app = Teaching::with(&[(existing, -4_000)]).await;
        app.teach(older.0, "both", older.1).await;
        app.teach(newer.0, "both", newer.1).await;
        let imported = "COMPRA 0000 MERCADINHO COMBUSTIVEL GAIA";
        app.import("05-04-2026", &[(imported, -4_000)]).await;
        for description in [existing, imported] {
            assert_eq!(app.state(description).await, state(older.1, "rule"));
        }
    }
}

// S-003/AC-8
#[tokio::test]
async fn s003_ac8_a_rule_with_fewer_than_3_characters_is_not_created() {
    let app = Teaching::with(&[(GYM, -3_000)]).await;
    for text in ["", "GI", " G "] {
        let input = json!({
            "text": text, "direction": "out", "category_id": app.category(LEISURE).await
        });
        let refused = app.app.running.post(RULES, &input).await;
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_problem(&refused, status, "rule_text_too_short");
    }
    assert_eq!(app.app.count("rules"), app.starting_rules());
    assert_eq!(app.state(GYM).await, state(UNCATEGORIZED, "default"));
}

// S-003/AC-9
#[tokio::test]
async fn s003_ac9_a_rule_is_proposed_for_the_direction_of_the_movement() {
    let movements = [
        ("CLUBE INVENTADO A", 500),
        ("CLUBE INVENTADO B", 600),
        ("CLUBE INVENTADO C", -700),
        ("CLUBE INVENTADO D", -800),
    ];
    for (corrected, direction, others) in [
        (movements[0].0, "in", [movements[1].0]),
        (movements[2].0, "out", [movements[3].0]),
    ] {
        let app = Teaching::with(&movements).await;
        let proposal = &app.correct(corrected, "Reembolsos").await["rule_proposal"];
        assert_eq!(proposal["direction"], direction);
        let preview = app.preview("CLUBE INVENTADO", direction).await;
        let example = [(others[0], 1)];
        assert_eq!(preview, preview_of(1, &example, json!([])));
        let outcome = app.teach("CLUBE INVENTADO", direction, "Reembolsos").await;
        assert_eq!(outcome["rule"]["decided_count"], 1);
        assert_eq!(outcome["changed_count"], 1);
        for (description, _) in movements {
            let is_taken = others.contains(&description);
            let source = app.state(description).await.1;
            assert_eq!(source == "rule", is_taken, "{description}");
        }
        // Changed by the person before confirming.
        assert_eq!(
            app.preview("CLUBE INVENTADO", "both").await["match_count"],
            3
        );
    }
}

// S-003/AC-10
#[tokio::test]
async fn s003_ac10_what_an_older_rule_keeps_is_told_and_does_not_count() {
    let names: Vec<_> = (1..=12)
        .map(|number| format!("COMPRA {number:04} CONTINENTE COMBUSTIVEL MAIA"))
        .collect();
    let movements: Vec<_> = names.iter().map(|name| (name.as_str(), -4_000)).collect();
    let app = Teaching::with(&movements).await;
    let outcome = app.teach("CONTINENTE COMBUSTIVEL", "both", FUEL).await;
    assert_eq!(outcome["changed_count"], 0);
    assert_eq!(outcome["rule"]["decided_count"], 0);
    let held_back = &outcome["held_back"];
    assert_eq!(held_back.as_array().unwrap().len(), 1);
    assert_eq!(held_back[0]["text"], "CONTINENTE");
    assert_eq!(held_back[0]["category_name"], "Supermercado");
    assert_eq!(held_back[0]["transaction_count"], 12);
    for name in &names {
        assert_eq!(app.state(name).await, state("Supermercado", "rule"));
    }

    let free = app.teach("NADA QUE EXISTA", "both", FUEL).await;
    assert_eq!(free["held_back"], json!([]));
}

// S-003/AC-11
#[tokio::test]
async fn s003_ac11_a_corrected_movement_keeps_its_category_when_the_rule_is_held_back() {
    let corrected = "COMPRA 4821 CONTINENTE COMBUSTIVEL MAIA";
    let other = "COMPRA 9977 CONTINENTE COMBUSTIVEL MAIA";
    let app = Teaching::with(&[(corrected, -4_000), (other, -4_000)]).await;
    let proposal = &app.correct(corrected, FUEL).await["rule_proposal"];
    assert_eq!(proposal["text"], "CONTINENTE COMBUSTIVEL MAIA");
    assert_eq!(proposal["preview"]["held_back"][0]["transaction_count"], 1);
    let text = proposal["text"].as_str().unwrap();
    let outcome = app.teach(text, "out", FUEL).await;
    assert_eq!(outcome["held_back"][0]["transaction_count"], 1);
    assert_eq!(app.state(corrected).await, state(FUEL, "manual"));
    assert_eq!(app.state(other).await, state("Supermercado", "rule"));
}

// Behavior 3, the edge of a deleted category: what no rule decided although an
// older one matches it goes to the older rule, and counts as changed.
#[tokio::test]
async fn sp006_what_was_left_without_a_rule_is_evaluated_in_the_normal_way() {
    let left = "CONTINENTE GINASIO FITUP";
    let app = Teaching::with(&[(left, -100)]).await;
    app.app
        .store()
        .execute(
            "UPDATE category_assignments SET source = 'default', rule_id = NULL,
                 category_id = (SELECT id FROM categories WHERE name = 'Compras')",
            [],
        )
        .unwrap();
    let outcome = app.teach("GINASIO FITUP", "both", LEISURE).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(outcome["held_back"][0]["transaction_count"], 1);
    assert_eq!(app.state(left).await, state("Supermercado", "rule"));
}

// Review of cycle 05, suggestion 1.
#[tokio::test]
async fn sp006_a_proposal_names_the_place_and_not_the_operation_or_half_a_word() {
    let phone = "PAG SERV 20151 / 123 OPERADORA INVENTADA";
    let bar = "COMPRA 4821 BAR 12";
    let app = Teaching::with(&[
        (phone, -100),
        ("PAG SERV 20151 / 456 EDP COMERCIAL", -100),
        ("PAG SERV 20999 / 789 OPERADORA INVENTADA", -100),
        (bar, -100),
        (bar, -200),
        ("COMPRA 4821 BARBEARIA DO ZE", -100),
        ("COMPRA 4821 CALCADO BARCELOS", -100),
    ])
    .await;
    let proposal = &app.correct(phone, "Compras").await["rule_proposal"];
    assert_eq!(proposal["text"], "OPERADORA INVENTADA");
    let example = [("PAG SERV 20999 / 789 OPERADORA INVENTADA", 1)];
    assert_eq!(proposal["preview"], preview_of(1, &example, json!([])));
    let proposal = &app.correct(bar, LEISURE).await["rule_proposal"];
    assert_eq!(proposal["text"], bar);
    assert_eq!(proposal["preview"], preview_of(1, &[(bar, 1)], json!([])));
}

// QA of cycle 05, finding 3: which movements, not only how many.
#[tokio::test]
async fn sp006_the_preview_names_the_descriptions_that_would_change() {
    let app = Teaching::with(&[
        ("CLUBE Z", -1),
        ("CLUBE Z", -2),
        ("CLUBE D", -1),
        ("CLUBE Á", -1),
        ("CLUBE C", -1),
        ("CLUBE B", -1),
        ("CLUBE E", -1),
        // Neither of these would change.
        ("CLUBE CONTINENTE", -1),
        ("CLUBE POR MIM", -1),
        // Of the other direction.
        ("CLUBE ENTRADA", 1),
    ])
    .await;
    app.correct("CLUBE POR MIM", "Compras").await;
    let preview = app.preview("clube", "out").await;
    assert_eq!(preview["applies_count"], 7);
    let example = |description: &str, count| json!({ "description": description, "count": count });
    let expected = [
        example("CLUBE Z", 2),
        example("CLUBE Á", 1),
        example("CLUBE B", 1),
        example("CLUBE C", 1),
        example("CLUBE D", 1),
    ];
    assert_eq!(preview["examples"], json!(expected));
}

// QA of cycle 05, finding 2.
#[tokio::test]
async fn sp006_there_is_no_rule_to_the_uncategorized_category() {
    let other = "COMPRA 9977 GINASIO FITUP PORTO";
    let app = Teaching::with(&[(GYM, -3_000), (other, -3_000)]).await;
    app.correct(GYM, LEISURE).await;
    let correction = app.correct(GYM, UNCATEGORIZED).await;
    let names = correction.as_object().unwrap();
    assert!(!names.contains_key("rule_proposal"));
    assert_eq!(correction["transaction"]["category_name"], UNCATEGORIZED);
    assert_eq!(app.state(GYM).await, state(UNCATEGORIZED, "default"));

    // By its kind, whatever its name.
    app.app
        .store()
        .execute_batch(
            "UPDATE categories SET name = 'A rever', normalized_name = 'a rever'
             WHERE kind = 'uncategorized'",
        )
        .unwrap();
    let rule =
        |category: String| json!({ "text": "FITUP", "direction": "out", "category_id": category });
    let to_none = rule(app.category("A rever").await);
    for route in [RULES, RULE_PREVIEW] {
        let refused = app.app.running.post(route, &to_none).await;
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_problem(&refused, status, "validation_failed");
    }
    assert_eq!(app.app.count("rules"), app.starting_rules());

    let accepted = rule(app.category(LEISURE).await);
    let preview = app.app.running.post(RULE_PREVIEW, &accepted).await;
    preview.assert_status_ok();
    // The movement without a category too: no longer set by hand.
    assert_eq!(body(&preview)["match_count"], 2);
}

// SP-006/TC-1, the numbers behind the screen.
#[tokio::test]
async fn sp006_tc1_what_gets_a_category_leaves_the_filtered_list() {
    let app = Teaching::with(&[
        (GYM, -3_000),
        ("COMPRA 0001 GINASIO FITUP PORTO", -3_000),
        ("COMPRA 0002 GINASIO FITUP PORTO", -3_000),
        ("OUTRA LOJA", -100),
        ("COMPRA CONTINENTE", -200),
    ])
    .await;
    let id = app.category(UNCATEGORIZED).await;
    let list = format!("{TRANSACTIONS}?category_id={id}");
    for expected in [4, 1] {
        assert_eq!(app.get(&list).await["total_count"], expected);
        let note = &app.get(SUMMARY).await["uncategorized"];
        assert_eq!(note["transaction_count"], expected);
        if expected == 4 {
            app.correct(GYM, LEISURE).await;
            app.teach("GINASIO FITUP PORTO", "out", LEISURE).await;
        }
    }
    assert_eq!(app.get(TRANSACTIONS).await["total_count"], 5);
}

// SP-006/TC-4
#[tokio::test]
async fn sp006_tc4_a_proposal_fits_a_rule_or_is_too_short_with_an_empty_preview() {
    let long = "LOJA COM UM NOME INVENTADO ".repeat(12)[..300]
        .trim()
        .to_string();
    let same = format!("{long} OUTRA");
    let app = Teaching::with(&[(&long, -100), (&same, -100), ("12", -100), ("12 3", -100)]).await;
    let proposal = &app.correct(&long, "Compras").await["rule_proposal"];
    let text = proposal["text"].as_str().unwrap();
    assert!((3..=100).contains(&text.chars().count()));
    assert!(long.contains(text));
    assert_eq!(proposal["preview"], preview_of(1, &[(&same, 1)], json!([])));
    app.teach(text, "out", "Compras").await;
    assert_eq!(app.state(&same).await, state("Compras", "rule"));

    let proposal = &app.correct("12", "Compras").await["rule_proposal"];
    let empty = json!({
        "text": "12", "direction": "out", "preview": preview_of(0, &[], json!([]))
    });
    assert_eq!(*proposal, empty);
}

#[tokio::test]
async fn sp006_what_does_not_exist_or_is_of_another_owner_is_refused() {
    let app = Teaching::with(&[(GYM, -3_000)]).await;
    app.app
        .store()
        .execute_batch(
            "INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now');
             INSERT INTO categories VALUES ('c2', 'second', 'Lazer', 'lazer', 'spending', 0, 0);
             INSERT INTO rules VALUES
                 ('r2', 'second', 'FITUP', 'fitup', 'both', 'c2', 'own', 1, 'now');
             INSERT INTO imports VALUES ('i2', 'second', 'a2', 'a.csv', 'now', 1, 0, 0);
             INSERT INTO transactions
                 VALUES ('t2', 'second', 'a2', 'i2', 1, '2026-03-05', 'FITUP', 'fitup', -100);
             INSERT INTO category_assignments VALUES ('t2', 'c2', 'default', NULL);",
        )
        .unwrap();
    let running = &app.app.running;
    let mine = app.transaction(GYM).await["id"].clone();
    let mine = mine.as_str().unwrap();
    let leisure = app.category(LEISURE).await;
    let nobody = "00000000-0000-4000-8000-000000000009";
    for (transaction, category) in [
        ("t2", leisure.as_str()),
        (nobody, &leisure),
        ("%FF", &leisure),
        (mine, "c2"),
        (mine, nobody),
        (mine, ""),
    ] {
        let input = json!({ "category_id": category });
        let refused = running.put(&category_of(transaction), &input).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }
    for category in ["c2", nobody] {
        let input = json!({ "text": "FITUP", "direction": "both", "category_id": category });
        for route in [RULES, RULE_PREVIEW] {
            let refused = running.post(route, &input).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
        }
    }
    assert_eq!(app.app.count("rules"), app.starting_rules() + 1);
    assert_eq!(app.state(GYM).await, state(UNCATEGORIZED, "default"));

    // Neither the movement nor the rule of the other owner takes part.
    assert_eq!(
        app.preview("FITUP", "both").await,
        preview_of(1, &[(GYM, 1)], json!([]))
    );
    let outcome = app.teach("FITUP", "both", LEISURE).await;
    assert_eq!(outcome["changed_count"], 1);
    let theirs: String = app
        .app
        .store()
        .query_row(
            "SELECT category_id FROM category_assignments WHERE transaction_id = 't2'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(theirs, "c2");
}

// SP-001/TC-6 for the two changes: identifiers and counts, nothing else.
#[cfg(unix)]
#[test]
fn sp006_the_log_has_no_description_and_no_text_of_a_rule() {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let input = json!({ "name": "Conta", "type": "checking" });
    let (_, account) = process.send_json("POST", "/api/accounts", &input);
    let account = account["id"].as_str().unwrap();
    let file = Statement::checking()
        .movement("05-03-2026", "COMPRA 4821 MARCADOR DA LOJA", -4_321_987)
        .movement("04-03-2026", "COMPRA 9977 MARCADOR DA LOJA", -100)
        .exported();
    let preview = process.import(account, &file);
    assert_eq!(preview["import"]["added_count"], 2);
    let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
    let (_, page) = process.send_json("GET", TRANSACTIONS, &Value::Null);
    let category = &categories[0]["id"];
    let transaction = &page["items"][0]["id"];
    let address = category_of(transaction.as_str().unwrap());
    let input = json!({ "category_id": category });
    let (status, _) = process.send_json("PUT", &address, &input);
    assert_eq!(status, 200);
    let rule = json!({ "text": "MARCADOR", "direction": "out", "category_id": category });
    let (status, _) = process.send_json("POST", RULE_PREVIEW, &rule);
    assert_eq!(status, 200);
    let (status, outcome) = process.send_json("POST", RULES, &rule);
    assert_eq!(status, 201);

    let output = process.stop("INT");
    assert!(output.stderr.is_empty());
    let written = String::from_utf8(output.stdout.clone()).unwrap();
    for secret in ["MARCADOR", "marcador", "4321987", "Conta"] {
        assert!(!written.contains(secret), "{secret:?} was written");
    }
    let lines = crate::process::logged(&output.stdout);
    let line = |event: &str| {
        let mut line = lines
            .iter()
            .find(|line| line["event"] == event)
            .unwrap()
            .clone();
        assert!(line["duration_ms"].is_u64());
        line.as_object_mut().unwrap().remove("duration_ms");
        line
    };
    assert_eq!(
        line("category_corrected"),
        json!({
            "event": "category_corrected",
            "transaction_id": transaction,
            "category_id": category
        })
    );
    assert_eq!(
        line("rule_created"),
        json!({
            "event": "rule_created",
            "rule_id": outcome["rule"]["id"],
            "category_id": category,
            "changed_count": 1,
            "held_back_count": 0
        })
    );
}
