//! S-004/AC-7 to AC-10, S-003/AC-12 and SP-010/TC-1, TC-2, TC-3 and TC-6 (API
//! side): the rules listed, changed and deleted. Invented names.

use axum::http::StatusCode;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::body;
use crate::sp004_contract::TRANSACTIONS;
use crate::sp006_contract::{RULES, RULE_PREVIEW};
use crate::sp006_rules::{state, Teaching, FUEL, LEISURE, UNCATEGORIZED};
use crate::sp010_contract::{rule_address, NOBODY};

pub const GROCERIES: &str = "Supermercado";
pub const HEALTH: &str = "Saúde";

impl Teaching {
    /// Every rule, page after page.
    pub async fn rules(&self) -> Vec<Value> {
        let mut rules = Vec::new();
        loop {
            let address = format!("{RULES}?limit=20&offset={}", rules.len());
            let page = self.get(&address).await;
            let items = page["items"].as_array().unwrap();
            rules.extend(items.iter().cloned());
            if items.is_empty() {
                assert_eq!(page["total_count"], rules.len());
                return rules;
            }
        }
    }

    pub async fn rule(&self, id: &str) -> Value {
        let mut rules = self.rules().await.into_iter();
        rules.find(|rule| rule["id"] == id).unwrap()
    }

    pub async fn change(&self, id: &str, change: &Value) -> Value {
        let answer = self.app.running.patch(&rule_address(id), change).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn delete_rule(&self, id: &str) -> Value {
        let answer = self.app.running.delete(&rule_address(id)).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn preview_change(&self, id: &str, text: &str, direction: &str) -> Value {
        let input = json!({ "text": text, "direction": direction, "rule_id": id });
        let answer = self.app.running.post(RULE_PREVIEW, &input).await;
        answer.assert_status_ok();
        body(&answer)
    }

    /// Teaches a rule for both directions; its id.
    pub async fn taught(&self, text: &str, category: &str) -> String {
        let outcome = self.teach(text, "both", category).await;
        outcome["rule"]["id"].as_str().unwrap().to_string()
    }

    pub async fn assert_states(&self, expected: &[(&str, &str, &str)]) {
        for (description, category, source) in expected {
            let found = self.state(description).await;
            assert_eq!(found, state(category, source), "{description}");
        }
    }

    /// What the interface can see, but for the order.
    pub async fn seen(&self) -> (Vec<Value>, Value) {
        let page = self.get(&format!("{TRANSACTIONS}?limit=200")).await;
        (self.rules().await, page)
    }
}

// S-004/AC-7
#[tokio::test]
async fn s004_ac7_every_rule_is_listed_the_oldest_first_with_what_it_decides() {
    let app = Teaching::with(&[
        ("COMPRA CONTINENTE MAIA", -100),
        ("COMPRA CONTINENTE COMBUSTIVEL MAIA", -200),
        ("COMPRA CONTINENTE GAIA", -300),
        ("CLUBE INVENTADO A", 500),
        ("CLUBE INVENTADO B", -600),
    ])
    .await;
    app.taught("CONTINENTE COMBUSTIVEL", FUEL).await;
    app.teach("clube  inventado", "in", LEISURE).await;
    app.correct("COMPRA CONTINENTE GAIA", HEALTH).await;

    let rules = app.rules().await;
    let starting: Value =
        serde_json::from_str(include_str!("../../starting_data/starting-data.pt-PT.json")).unwrap();
    let starting = starting["rules"].as_array().unwrap();
    assert_eq!(rules.len(), starting.len() + 2);
    for (position, rule) in rules.iter().enumerate() {
        assert_eq!(rule["sequence"], position + 1);
        assert_eq!(rule.as_object().unwrap().len(), 8);
        if let Some(expected) = starting.get(position) {
            assert_eq!(rule["text"], expected["text"]);
            assert_eq!(rule["direction"], expected["direction"]);
            assert_eq!(rule["origin"], "starting");
        }
        let decided = match rule["text"].as_str().unwrap() {
            // One of its three was set by hand.
            "CONTINENTE" => 2,
            "clube inventado" => 1,
            // Entirely held back by the older one.
            _ => 0,
        };
        assert_eq!(rule["decided_count"], decided, "{}", rule["text"]);
        let name = rule["category_name"].as_str().unwrap();
        assert_eq!(rule["category_id"], json!(app.category(name).await));
    }
    let own: Vec<_> = rules[starting.len()..]
        .iter()
        .map(|rule| (&rule["text"], &rule["origin"], &rule["direction"]))
        .collect();
    let (own_origin, both, only_in) = (json!("own"), json!("both"), json!("in"));
    assert_eq!(
        own,
        [
            (&json!("CONTINENTE COMBUSTIVEL"), &own_origin, &both),
            (&json!("clube inventado"), &own_origin, &only_in)
        ]
    );

    let leisure = app.category(LEISURE).await;
    let of_leisure: Vec<_> = rules
        .iter()
        .filter(|rule| rule["category_id"] == json!(leisure))
        .collect();
    let page = app.get(&format!("{RULES}?category_id={leisure}")).await;
    assert_eq!(page["items"], json!(of_leisure));
    assert_eq!(page["total_count"], of_leisure.len());
    let nothing = app.get(&format!("{RULES}?category_id={NOBODY}")).await;
    assert_eq!(nothing, json!({ "items": [], "total_count": 0 }));
}

// S-004/AC-8, with a held-back result: decided before, matched now, kept by an
// older rule, and set by hand.
#[tokio::test]
async fn s004_ac8_a_changed_rule_gives_back_and_takes_and_says_what_is_held_back() {
    let app = Teaching::with(&[
        ("LOJA AZUL UM", -100),
        ("LOJA AZUL DOIS", -100),
        ("LOJA AZUL MAR", -100),
        ("LOJA VERDE UM", -100),
        ("LOJA VERDE DOIS", -100),
        ("LOJA VERDE CONTINENTE", -100),
        ("LOJA VERDE MINHA", -100),
        ("OUTRA COISA", -100),
    ])
    .await;
    let id = app.taught("LOJA AZUL", LEISURE).await;
    app.taught("AZUL MAR", FUEL).await;
    app.taught("VERDE DOIS", FUEL).await;
    app.correct("LOJA VERDE MINHA", HEALTH).await;
    let before = app.rule(&id).await;
    assert_eq!(before["decided_count"], 3);

    let preview = app.preview_change(&id, "LOJA VERDE", "both").await;
    let outcome = app.change(&id, &json!({ "text": " LOJA  VERDE " })).await;
    let mut expected = before.clone();
    expected["text"] = json!("LOJA VERDE");
    expected["decided_count"] = json!(2);
    assert_eq!(
        outcome,
        json!({
            "rule": expected,
            // Two gone back, one to the newer rule; one taken from nothing
            // and one from a newer rule.
            "changed_count": 5,
            "held_back": [{
                "rule_id": app.rule_id("CONTINENTE"),
                "text": "CONTINENTE",
                "category_id": app.category(GROCERIES).await,
                "category_name": GROCERIES,
                "transaction_count": 1
            }]
        })
    );
    assert_eq!(preview["applies_count"], 2);
    assert_eq!(preview["held_back"], outcome["held_back"]);
    app.assert_states(&[
        ("LOJA AZUL UM", UNCATEGORIZED, "default"),
        ("LOJA AZUL DOIS", UNCATEGORIZED, "default"),
        ("LOJA AZUL MAR", FUEL, "rule"),
        ("LOJA VERDE UM", LEISURE, "rule"),
        ("LOJA VERDE DOIS", LEISURE, "rule"),
        ("LOJA VERDE CONTINENTE", GROCERIES, "rule"),
        ("LOJA VERDE MINHA", HEALTH, "manual"),
        ("OUTRA COISA", UNCATEGORIZED, "default"),
    ])
    .await;
    assert_eq!(app.rule(&id).await, expected, "told and listed the same");
}

// S-004/AC-8: only the category, or only the direction; and nothing at all.
#[tokio::test]
async fn s004_ac8_one_member_is_changed_and_the_others_stay() {
    let app = Teaching::with(&[("CLUBE INVENTADO A", 500), ("CLUBE INVENTADO B", -600)]).await;
    let id = app.taught("CLUBE INVENTADO", LEISURE).await;
    let to_health = json!({ "category_id": app.category(HEALTH).await });
    let outcome = app.change(&id, &to_health).await;
    assert_eq!(outcome["changed_count"], 2);
    assert_eq!(outcome["held_back"], json!([]));
    assert_eq!(outcome["rule"]["category_name"], HEALTH);
    assert_eq!(outcome["rule"]["text"], "CLUBE INVENTADO");
    app.assert_states(&[("CLUBE INVENTADO A", HEALTH, "rule")])
        .await;

    for same in [json!({}), to_health, json!({ "text": "CLUBE INVENTADO" })] {
        let before = app.seen().await;
        let outcome = app.change(&id, &same).await;
        assert_eq!(outcome["changed_count"], 0);
        assert_eq!(outcome["rule"]["decided_count"], 2);
        assert_eq!(app.seen().await, before);
    }

    let outcome = app.change(&id, &json!({ "direction": "out" })).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(outcome["rule"]["direction"], "out");
    assert_eq!(outcome["rule"]["decided_count"], 1);
    app.assert_states(&[
        ("CLUBE INVENTADO A", UNCATEGORIZED, "default"),
        ("CLUBE INVENTADO B", HEALTH, "rule"),
    ])
    .await;
}

// "Tests" of the spec, AC-8: an older rule that no longer matches releases its
// transactions to the newer one. A starting rule is like any other.
#[tokio::test]
async fn s004_ac8_an_older_rule_that_stops_matching_releases_its_movements() {
    let fuel = "COMPRA CONTINENTE COMBUSTIVEL MAIA";
    let app = Teaching::with(&[(fuel, -100), ("COMPRA CONTINENTE GAIA", -100)]).await;
    let newer = app.taught("CONTINENTE COMBUSTIVEL", FUEL).await;
    assert_eq!(app.rule(&newer).await["decided_count"], 0);
    let older = app.rule_id("CONTINENTE");
    let change = json!({ "text": "CONTINENTE GAIA" });
    let outcome = app.change(&older, &change).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(outcome["rule"]["origin"], "starting");
    app.assert_states(&[
        (fuel, FUEL, "rule"),
        ("COMPRA CONTINENTE GAIA", GROCERIES, "rule"),
    ])
    .await;
    assert_eq!(app.rule(&newer).await["decided_count"], 1);
}

// S-004/AC-9, with the example of the story.
#[tokio::test]
async fn s004_ac9_what_a_deleted_rule_decided_goes_to_the_next_that_matches() {
    let fuel = "COMPRA CONTINENTE COMBUSTIVEL MAIA";
    let app = Teaching::with(&[
        (fuel, -100),
        ("COMPRA CONTINENTE GAIA", -100),
        ("COMPRA CONTINENTE MINHA", -100),
        ("COMPRA LIDL", -100),
    ])
    .await;
    app.taught("CONTINENTE COMBUSTIVEL", FUEL).await;
    app.correct("COMPRA CONTINENTE MINHA", HEALTH).await;
    let deleted = app.rule_id("CONTINENTE");
    let mut left = app.rules().await;
    left.retain(|rule| rule["id"] != json!(deleted));

    let answer = app.delete_rule(&deleted).await;
    assert_eq!(answer, json!({ "changed_count": 2 }));
    app.assert_states(&[
        (fuel, FUEL, "rule"),
        ("COMPRA CONTINENTE GAIA", UNCATEGORIZED, "default"),
        ("COMPRA CONTINENTE MINHA", HEALTH, "manual"),
        ("COMPRA LIDL", GROCERIES, "rule"),
    ])
    .await;
    // The others are as they were, but for what they decide now.
    let last = left.last_mut().unwrap();
    last["decided_count"] = json!(1);
    assert_eq!(app.rules().await, left);
    let again = app.app.running.delete(&rule_address(&deleted)).await;
    assert_problem(&again, StatusCode::NOT_FOUND, "not_found");
}

// A rule that takes over what is of the same category changes nothing that is
// told, and is the one that decides.
#[tokio::test]
async fn s004_ac9_only_what_changes_of_category_is_counted() {
    let app = Teaching::with(&[("LOJA AZUL", -100)]).await;
    let first = app.taught("LOJA", LEISURE).await;
    let second = app.taught("AZUL", LEISURE).await;
    let answer = app.delete_rule(&first).await;
    assert_eq!(answer, json!({ "changed_count": 0 }));
    assert_eq!(app.rule(&second).await["decided_count"], 1);
}

// S-004/AC-10: a rule created directly and one created from a correction, with
// and without an older rule that holds it back.
#[tokio::test]
async fn s004_ac10_a_rule_created_directly_is_like_one_from_a_correction() {
    for (corrected, others) in [
        (
            "COMPRA 4821 GINASIO FITUP",
            ["COMPRA 1 GINASIO FITUP", "GINASIO FITUP 2"],
        ),
        (
            "COMPRA 4821 CONTINENTE COMBUSTIVEL",
            ["CONTINENTE COMBUSTIVEL A", "CONTINENTE COMBUSTIVEL B"],
        ),
    ] {
        let movements = [(corrected, -100), (others[0], -100), (others[1], -100)];
        let direct = Teaching::with(&movements).await;
        let after = Teaching::with(&movements).await;
        let proposal = &after.correct(corrected, FUEL).await["rule_proposal"];
        let text = proposal["text"].as_str().unwrap();
        // The same movement set by hand, for the counts to be of the same ones.
        direct.correct(corrected, FUEL).await;
        let preview = direct.preview(text, "out").await;
        assert_eq!(preview["examples"], proposal["preview"]["examples"]);

        let mut outcomes = Vec::new();
        for app in [&direct, &after] {
            let mut outcome = app.teach(text, "out", FUEL).await;
            assert_eq!(outcome["rule"]["sequence"], app.starting_rules() + 1);
            assert_eq!(outcome["changed_count"], preview["applies_count"]);
            outcome["rule"]["id"] = Value::Null;
            outcome["rule"]["category_id"] = Value::Null;
            for held in outcome["held_back"].as_array_mut().unwrap() {
                held["rule_id"] = Value::Null;
                held["category_id"] = Value::Null;
            }
            outcomes.push(outcome);
        }
        assert_eq!(outcomes[0], outcomes[1]);
        for other in others {
            assert_eq!(direct.state(other).await, after.state(other).await);
        }
    }
}

// S-003/AC-12: after leaving a category given by hand, and one given by a rule
// that still matches.
#[tokio::test]
async fn s003_ac12_a_movement_without_a_category_is_left_to_the_later_rules() {
    let (by_hand, by_rule) = ("COMPRA GINASIO FITUP", "COMPRA CONTINENTE MAIA");
    let app = Teaching::with(&[(by_hand, -100), (by_rule, -100)]).await;
    app.correct(by_hand, HEALTH).await;
    for description in [by_hand, by_rule] {
        let correction = app.correct(description, UNCATEGORIZED).await;
        assert_eq!(correction["transaction"]["source"], "default");
        assert!(correction.get("rule_proposal").is_none());
        // The rule that matches does not take it at that moment.
        let left = state(UNCATEGORIZED, "default");
        assert_eq!(app.state(description).await, left);
    }
    // Nor do an import and the change of an unrelated rule.
    app.import("06-03-2026", &[("COMPRA CONTINENTE GAIA", -100)])
        .await;
    let unrelated = app.rule_id("LIDL");
    app.change(&unrelated, &json!({ "text": "LIDL MAIS" }))
        .await;
    app.assert_states(&[
        (by_hand, UNCATEGORIZED, "default"),
        (by_rule, UNCATEGORIZED, "default"),
    ])
    .await;

    assert_eq!(app.preview("FITUP", "both").await["applies_count"], 1);
    let outcome = app.teach("FITUP", "both", LEISURE).await;
    assert_eq!(outcome["changed_count"], 1);
    // An older rule matches this one: it decides, as in the normal way.
    let outcome = app.teach("CONTINENTE MAIA", "both", FUEL).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(outcome["held_back"][0]["transaction_count"], 1);
    app.assert_states(&[(by_hand, LEISURE, "rule"), (by_rule, GROCERIES, "rule")])
        .await;
}

// Behavior 8: what an earlier version left set by hand without a category.
#[tokio::test]
async fn sp010_a_movement_left_by_hand_without_a_category_is_open_to_rules() {
    let gym = "COMPRA GINASIO FITUP";
    let app = Teaching::with(&[(gym, -100)]).await;
    app.app
        .store()
        .execute("UPDATE category_assignments SET source = 'manual'", [])
        .unwrap();
    assert_eq!(app.preview("FITUP", "out").await["applies_count"], 1);
    let outcome = app.teach("FITUP", "out", LEISURE).await;
    assert_eq!(outcome["changed_count"], 1);
    assert_eq!(app.state(gym).await, state(LEISURE, "rule"));
}

// SP-010/TC-1
#[tokio::test]
async fn sp010_tc1_what_was_set_by_hand_is_not_touched_by_a_change_or_a_deletion() {
    let (mine, other) = ("LOJA AZUL MINHA", "LOJA AZUL");
    let app = Teaching::with(&[(mine, -100), (other, -100)]).await;
    let id = app.taught("LOJA AZUL", LEISURE).await;
    // By hand in the very category of the rule, too.
    for category in [HEALTH, LEISURE] {
        app.correct(mine, category).await;
        let to_fuel = json!({ "category_id": app.category(FUEL).await });
        let back = json!({ "category_id": app.category(LEISURE).await });
        for change in [to_fuel, json!({ "text": "AZUL" }), back] {
            app.change(&id, &change).await;
            assert_eq!(app.state(mine).await, state(category, "manual"));
        }
    }
    assert_eq!(app.delete_rule(&id).await["changed_count"], 1);
    app.assert_states(&[(mine, LEISURE, "manual"), (other, UNCATEGORIZED, "default")])
        .await;
}

// SP-010/TC-2
#[tokio::test]
async fn sp010_tc2_a_changed_rule_keeps_its_age() {
    let shared = "LOJA AZUL MAR";
    let app = Teaching::with(&[(shared, -100)]).await;
    let older = app.taught("LOJA", LEISURE).await;
    app.taught("AZUL", FUEL).await;
    let created = |app: &Teaching| -> (u32, String) {
        app.app
            .store()
            .query_row(
                "SELECT sequence, created_at FROM rules WHERE id = ?1",
                [&older],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    };
    let (age, place) = (created(&app), app.rules().await.len() - 2);
    for change in [
        json!({ "text": "MAR" }),
        json!({ "direction": "out" }),
        json!({ "category_id": app.category(HEALTH).await }),
    ] {
        app.change(&older, &change).await;
        assert_eq!(created(&app), age);
        assert_eq!(app.rules().await[place]["id"], json!(older));
        assert_eq!(app.rule(&older).await["decided_count"], 1);
    }
    let later = "OUTRO AZUL MAR";
    app.import("06-03-2026", &[(later, -100)]).await;
    app.assert_states(&[(shared, HEALTH, "rule"), (later, HEALTH, "rule")])
        .await;
}

// SP-010/TC-3, what "Anular regra" does.
#[tokio::test]
async fn sp010_tc3_a_rule_just_created_is_undone() {
    let corrected = "COMPRA 4821 GINASIO FITUP";
    let others = [
        "COMPRA 1 GINASIO FITUP",
        "COMPRA 2 GINASIO FITUP",
        "GINASIO FITUP",
    ];
    let mut movements = vec![(corrected, -100)];
    movements.extend(others.map(|text| (text, -100)));
    let app = Teaching::with(&movements).await;
    app.correct(corrected, LEISURE).await;
    let before = app.seen().await;
    let outcome = app.teach("GINASIO FITUP", "out", LEISURE).await;
    assert_eq!(outcome["changed_count"], 3);
    let id = outcome["rule"]["id"].as_str().unwrap();
    assert_eq!(app.delete_rule(id).await["changed_count"], 3);
    assert_eq!(app.seen().await, before);
    app.assert_states(&[
        (corrected, LEISURE, "manual"),
        (others[0], UNCATEGORIZED, "default"),
    ])
    .await;
    app.import("06-03-2026", &[("GINASIO FITUP NOVO", -100)])
        .await;
    app.assert_states(&[("GINASIO FITUP NOVO", UNCATEGORIZED, "default")])
        .await;
}

// SP-010/TC-6
#[tokio::test]
async fn sp010_tc6_a_rule_text_loses_what_cannot_be_seen() {
    let plain = "COMPRA 4821 LOJA AZUL";
    let app = Teaching::with(&[(plain, -100), ("COMPRA 4821 OUTRA\u{200B} LOJA", -100)]).await;
    let outcome = app
        .teach("\u{202E}LO\u{200B}JA A\u{AD}ZUL\u{FEFF}", "out", LEISURE)
        .await;
    assert_eq!(outcome["rule"]["text"], "LOJA AZUL");
    assert_eq!(outcome["changed_count"], 1);
    let inside = "COMPRA 9977 LO\u{200B}JA AZ\u{2060}UL";
    app.import("06-03-2026", &[(inside, -100)]).await;
    app.assert_states(&[(plain, LEISURE, "rule"), (inside, LEISURE, "rule")])
        .await;
    // In a change and in the proposal too.
    let id = outcome["rule"]["id"].as_str().unwrap();
    let changed = app.change(id, &json!({ "text": "A\u{200B}ZUL" })).await;
    assert_eq!(changed["rule"]["text"], "AZUL");
    assert_eq!(changed["rule"]["decided_count"], 2);
    let correction = app.correct("COMPRA 4821 OUTRA\u{200B} LOJA", LEISURE).await;
    assert_eq!(correction["rule_proposal"]["text"], "OUTRA LOJA");

    let category = app.category(LEISURE).await;
    for invisible in [
        "\u{200B}\u{200B}\u{200B}",
        "\u{3164}\u{3164}\u{3164}",
        "\u{200B}AB\u{200B}",
    ] {
        let input = json!({ "text": invisible, "direction": "out", "category_id": category });
        let running = &app.app.running;
        for refused in [
            running.post(RULES, &input).await,
            running.post(RULE_PREVIEW, &input).await,
            running.patch(&rule_address(id), &input).await,
        ] {
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "rule_text_too_short");
        }
    }
}

// Review of cycle 06, suggestion 3: cycle 05 kept texts that are too short
// without their invisible characters. The rule can be given a text or deleted.
#[tokio::test]
async fn sp010_tc6_an_older_rule_that_is_too_short_now_asks_for_another_text() {
    let app = Teaching::with(&[("LOJA ABERTA", -100)]).await;
    let id = app.taught("NADA DISTO", LEISURE).await;
    let store = |text: &str| {
        app.app
            .store()
            .execute(
                "UPDATE rules SET text = ?1, normalized_text = ?1 WHERE id = ?2",
                [text, &id],
            )
            .unwrap();
    };
    let to_health = json!({ "category_id": app.category(HEALTH).await });
    for text in ["\u{3164}\u{3164}\u{3164}", "a\u{200B}b"] {
        store(text);
        let before = app.seen().await;
        for change in [&to_health, &json!({ "direction": "out" }), &json!({})] {
            let refused = app.app.running.patch(&rule_address(&id), change).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "rule_text_too_short");
        }
        assert_eq!(app.seen().await, before);
    }
    let with_text = json!({ "text": "LOJA", "category_id": app.category(HEALTH).await });
    assert_eq!(app.change(&id, &with_text).await["changed_count"], 1);
    // One that is long enough without them is changed, and loses them.
    store("LO\u{200B}JA");
    let outcome = app.change(&id, &to_health).await;
    assert_eq!(outcome["rule"]["text"], "LOJA");
    assert_eq!(outcome["rule"]["decided_count"], 1);
    store("a\u{200B}b");
    app.delete_rule(&id).await;
    app.assert_states(&[("LOJA ABERTA", UNCATEGORIZED, "default")])
        .await;
}

// The case of QA, "Tests" of the spec.
#[tokio::test]
async fn sp010_a_wrong_rule_deleted_leaves_its_place_to_the_right_one() {
    let first = "COMPRA 1111 MERCADINHO COMBUSTIVEL";
    let app = Teaching::with(&[(first, -100)]).await;
    let wrong = app.taught("MERCADINHO", GROCERIES).await;
    let right = app.teach("MERCADINHO COMBUSTIVEL", "both", FUEL).await;
    assert_eq!(right["held_back"][0]["rule_id"], json!(wrong));
    assert_eq!(right["changed_count"], 0);
    app.delete_rule(&wrong).await;
    let later = "COMPRA 2222 MERCADINHO COMBUSTIVEL";
    app.import("06-03-2026", &[(later, -100)]).await;
    app.assert_states(&[(first, FUEL, "rule"), (later, FUEL, "rule")])
        .await;
}

// Behavior 2: older rules hold the change back, newer ones do not, and its own
// stored text takes no part.
#[tokio::test]
async fn sp010_the_preview_of_a_change_is_what_the_change_does() {
    let app = Teaching::with(&[
        ("LOJA AZUL UM", -100),
        ("LOJA AZUL MAR", -100),
        ("LOJA AZUL MAR", -100),
        ("LOJA VERDE", -100),
        ("LOJA CONTINENTE", -100),
        ("LOJA AMARELA", 100),
    ])
    .await;
    let id = app.taught("LOJA AZUL", LEISURE).await;
    app.taught("LOJA VERDE", FUEL).await;
    let before = app.seen().await;
    let same = app.preview_change(&id, "LOJA AZUL", "both").await;
    assert_eq!(same["applies_count"], 3, "what it decides already");
    assert_eq!(same["held_back"], json!([]), "not by itself");
    let example = |text: &str, count| json!({ "description": text, "count": count });
    assert_eq!(
        same["examples"],
        json!([example("LOJA AZUL MAR", 2), example("LOJA AZUL UM", 1)])
    );
    // As the newest rule it would have nothing left.
    assert_eq!(app.preview("LOJA AZUL", "both").await["applies_count"], 0);

    for (text, direction, applies, held) in [
        ("LOJA", "out", 4, 1),
        ("LOJA", "both", 5, 1),
        ("LOJA VERDE", "both", 1, 0),
        ("CONTINENTE", "both", 0, 1),
        ("NADA DISTO", "in", 0, 0),
    ] {
        let preview = app.preview_change(&id, text, direction).await;
        assert_eq!(preview["applies_count"], applies, "{text} {direction}");
        assert_eq!(preview["match_count"], applies + held);
        let change = json!({ "text": text, "direction": direction });
        let outcome = app.change(&id, &change).await;
        assert_eq!(outcome["rule"]["decided_count"], preview["applies_count"]);
        assert_eq!(outcome["held_back"], preview["held_back"]);
    }
    app.change(&id, &json!({ "text": "LOJA AZUL", "direction": "both" }))
        .await;
    assert_eq!(app.seen().await, before);
}

#[tokio::test]
async fn sp010_a_rule_that_does_not_exist_or_is_of_another_owner_stays_as_it_is() {
    let app = Teaching::with(&[("COMPRA FITUP", -100)]).await;
    app.app
        .store()
        .execute_batch(
            "INSERT INTO categories VALUES ('c2', 'second', 'Lazer', 'lazer', 'spending', 0, 0);
             INSERT INTO rules VALUES
                 ('r2', 'second', 'FITUP', 'fitup', 'both', 'c2', 'own', 1, 'now');",
        )
        .unwrap();
    let before = app.seen().await;
    assert!(before.0.iter().all(|rule| rule["id"] != "r2"));
    let running = &app.app.running;
    for unknown in ["r2", NOBODY, "%FF"] {
        for refused in [
            running.delete(&rule_address(unknown)).await,
            running
                .patch(&rule_address(unknown), &json!({ "text": "OUTRO" }))
                .await,
        ] {
            assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
        }
        let input = json!({ "text": "FITUP", "direction": "in", "rule_id": unknown });
        let refused = running.post(RULE_PREVIEW, &input).await;
        assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    }

    // A category no rule can give, as when creating.
    let id = app.rule_id("LIDL");
    let uncategorized = app.category(UNCATEGORIZED).await;
    for category in [uncategorized.as_str(), "c2", NOBODY, ""] {
        let change = json!({ "text": "OUTRO", "category_id": category });
        let refused = running.patch(&rule_address(&id), &change).await;
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_problem(&refused, status, "validation_failed");
    }
    assert_eq!(app.seen().await, before);
    let theirs: (String, String) = app
        .app
        .store()
        .query_row(
            "SELECT text, category_id FROM rules WHERE id = 'r2'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(theirs, ("FITUP".into(), "c2".into()));
}

// Behavior 3 and 4: one unit of work.
#[tokio::test]
async fn sp010_a_failure_in_the_middle_changes_nothing() {
    let app = Teaching::with(&[("LOJA AZUL", -100), ("LOJA VERDE", -100)]).await;
    let id = app.taught("LOJA AZUL", LEISURE).await;
    let before = app.seen().await;
    for breaking in ["DELETE ON rules", "UPDATE ON category_assignments"] {
        app.app
            .store()
            .execute_batch(&format!(
                "CREATE TRIGGER breaks AFTER {breaking}
                 BEGIN SELECT RAISE(FAIL, 'provoked'); END;"
            ))
            .unwrap();
        let running = &app.app.running;
        let mut failures = vec![running.delete(&rule_address(&id)).await];
        if breaking.starts_with("UPDATE") {
            let change = json!({ "text": "LOJA VERDE" });
            failures.push(running.patch(&rule_address(&id), &change).await);
        }
        for failed in failures {
            let status = StatusCode::INTERNAL_SERVER_ERROR;
            assert_problem(&failed, status, "unexpected_error");
        }
        assert_eq!(app.seen().await, before, "{breaking}");
        app.app
            .store()
            .execute_batch("DROP TRIGGER breaks")
            .unwrap();
    }
}

// SP-001/TC-6 for the two events: identifiers and counts, nothing else.
#[cfg(unix)]
#[test]
fn sp010_the_log_of_a_change_and_a_deletion_has_no_text() {
    use crate::process::{data_folder, logged, RunningProcess};
    use bank_classifier::testing::statements::Statement;

    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    let file = Statement::checking()
        .movement("05-03-2026", "MARCADOR CONTINENTE", -100)
        .movement("04-03-2026", "MARCADOR DA LOJA", -100)
        .exported();
    process.import(&account, &file);
    let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
    let category = &categories[0]["id"];
    let rule = json!({ "text": "DA LOJA", "direction": "out", "category_id": category });
    let (_, outcome) = process.send_json("POST", RULES, &rule);
    let id = outcome["rule"]["id"].as_str().unwrap();
    let change = json!({ "text": "MARCADOR" });
    assert_eq!(
        process.send_json("PATCH", &rule_address(id), &change).0,
        200
    );
    let deleted = process.send_json("DELETE", &rule_address(id), &Value::Null);
    assert_eq!(deleted, (200, json!({ "changed_count": 1 })));

    let output = process.stop("INT");
    assert!(output.stderr.is_empty());
    let written = String::from_utf8(output.stdout.clone()).unwrap();
    for secret in ["MARCADOR", "marcador", "LOJA", "CONTINENTE"] {
        assert!(!written.contains(secret), "{secret:?} was written");
    }
    let lines = logged(&output.stdout);
    let line = |event: &str| {
        let mut found = lines.iter().filter(|line| line["event"] == event);
        let mut line = found.next().unwrap().clone();
        let duration = line.as_object_mut().unwrap().remove("duration_ms");
        assert!(duration.unwrap().is_u64());
        line
    };
    assert_eq!(
        line("rule_changed"),
        json!({ "event": "rule_changed", "rule_id": id, "category_id": category,
                "changed_count": 0, "held_back_count": 1 })
    );
    assert_eq!(
        line("rule_deleted"),
        json!({ "event": "rule_deleted", "rule_id": id, "changed_count": 1 })
    );
}
