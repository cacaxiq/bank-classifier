//! SP-008/TC-1 and TC-2 (API side): what a rule lets go and what it leaves
//! behind. `sp008_model` proves both over generated rules. Invented names.

use serde_json::{json, Value};

use crate::sp003_import::body;
use crate::sp006_contract::RULE_PREVIEW;
use crate::sp006_rules::{Teaching, FUEL, LEISURE, UNCATEGORIZED};
use crate::sp010_rules::HEALTH;

/// What is told of these descriptions, each with how many have it.
fn left(examples: &[(&str, u32)]) -> Value {
    let count: u32 = examples.iter().map(|(_, count)| count).sum();
    let examples: Vec<_> = examples
        .iter()
        .map(|(description, count)| json!({ "description": description, "count": count }))
        .collect();
    json!({ "transaction_count": count, "examples": examples })
}

// SP-008/TC-1
#[tokio::test]
async fn sp008_tc1_the_preview_counts_what_the_change_lets_go() {
    let app = Teaching::with(&[
        ("LOJA AZUL UM", -100),
        ("LOJA AZUL DOIS", 100),
        ("LOJA AZUL MAR", -100),
        ("LOJA AZUL MINHA", -100),
        ("LOJA VERDE", -100),
        ("AZUL CONTINENTE", -100),
    ])
    .await;
    let id = app.taught("LOJA AZUL", LEISURE).await;
    app.correct("LOJA AZUL MINHA", LEISURE).await;
    let before = app.seen().await;
    for (text, direction, released) in [
        ("LOJA AZUL", "both", 0),
        // Takes more, and lets nothing go.
        ("LOJA", "both", 0),
        ("LOJA AZUL", "out", 1),
        // Takes one and lets two go, without the one set by hand.
        ("LOJA AZUL MAR", "both", 2),
        ("LOJA VERDE", "both", 3),
        ("CONTINENTE", "in", 3),
    ] {
        let preview = app.preview_change(&id, text, direction).await;
        assert_eq!(preview["released_count"], released, "{text} {direction}");
        let change = json!({ "text": text, "direction": direction });
        app.change(&id, &change).await;
        let (_, page) = app.seen().await;
        let was = before.1["items"].as_array().unwrap().iter();
        let now = page["items"].as_array().unwrap().iter();
        let let_go = was
            .zip(now)
            .filter(|(was, _)| was["category_name"] == LEISURE && was["source"] == "rule")
            .filter(|(_, now)| now["category_name"] != LEISURE);
        assert_eq!(let_go.count(), released, "{text} {direction}");
        app.change(&id, &json!({ "text": "LOJA AZUL", "direction": "both" }))
            .await;
        assert_eq!(app.seen().await, before);
    }
    // Another category alone lets nothing go.
    let input = json!({ "text": "LOJA AZUL", "direction": "both", "rule_id": id,
                        "category_id": app.category(HEALTH).await });
    let preview = app.app.running.post(RULE_PREVIEW, &input).await;
    assert_eq!(body(&preview)["released_count"], 0);
    assert!(app
        .preview("LOJA", "both")
        .await
        .get("released_count")
        .is_none());
}

/// A wrong rule and the movement it began with, two more corrected before it,
/// one it decides, and one by hand in another category.
async fn wrong_rule() -> (Teaching, String) {
    let app = Teaching::with(&[
        ("CLUBE AZUL", -100),
        ("CLUBE AZUL", -200),
        ("CLUBE VERDE", 300),
        ("CLUBE MAR", -400),
        ("CLUBE LONGE", -500),
        ("OUTRA COISA", -600),
    ])
    .await;
    app.correct("CLUBE AZUL", LEISURE).await;
    let store = app.app.store();
    // The other of the same description, by hand too.
    let leisure = app.category(LEISURE).await;
    store
        .execute(
            "UPDATE category_assignments SET source = 'manual', category_id = ?1
             WHERE transaction_id IN
                 (SELECT id FROM transactions WHERE description = 'CLUBE AZUL')",
            [&leisure],
        )
        .unwrap();
    app.correct("CLUBE VERDE", LEISURE).await;
    app.correct("CLUBE LONGE", HEALTH).await;
    // In the category of the rule, but nothing it ever matched.
    app.correct("OUTRA COISA", LEISURE).await;
    let id = app.taught("CLUBE", LEISURE).await;
    app.assert_states(&[("CLUBE MAR", LEISURE, "rule")]).await;
    (app, id)
}

// SP-008/TC-2
#[tokio::test]
async fn sp008_tc2_a_change_tells_what_stays_by_hand_where_the_rule_had_put_it() {
    let azul = ("CLUBE AZUL", 2);
    let verde = ("CLUBE VERDE", 1);
    for (change, category, expected) in [
        // Another category: all of them.
        (json!({}), Some(FUEL), left(&[azul, verde])),
        (
            json!({ "text": "CLUBE MAR" }),
            Some(FUEL),
            left(&[azul, verde]),
        ),
        // Narrower: those it does not take any more.
        (json!({ "text": "CLUBE AZUL" }), None, left(&[verde])),
        (json!({ "text": "CLUBE MAR" }), None, left(&[azul, verde])),
        (json!({ "direction": "out" }), None, left(&[verde])),
        (json!({ "direction": "in" }), None, left(&[azul])),
        // Wider, or as it was: nothing.
        (json!({ "text": "CLU" }), None, Value::Null),
        (json!({ "text": "clube" }), None, Value::Null),
        (json!({}), Some(LEISURE), Value::Null),
        (json!({}), None, Value::Null),
    ] {
        let (app, id) = wrong_rule().await;
        let mut change = change;
        if let Some(category) = category {
            change["category_id"] = json!(app.category(category).await);
        }
        let outcome = app.change(&id, &change).await;
        assert_eq!(outcome["left_by_hand"], expected, "{change}");
        assert_eq!(outcome.get("left_by_hand").is_none(), expected.is_null());
        // Told, and not touched.
        app.assert_states(&[
            ("CLUBE AZUL", LEISURE, "manual"),
            ("CLUBE VERDE", LEISURE, "manual"),
            ("CLUBE LONGE", HEALTH, "manual"),
        ])
        .await;
    }
}

// SP-008/TC-2
#[tokio::test]
async fn sp008_tc2_a_deletion_tells_what_stays_by_hand_where_the_rule_had_put_it() {
    let (app, id) = wrong_rule().await;
    assert_eq!(
        app.delete_rule(&id).await,
        json!({
            "changed_count": 1,
            "left_by_hand": left(&[("CLUBE AZUL", 2), ("CLUBE VERDE", 1)])
        })
    );
    app.assert_states(&[
        ("CLUBE AZUL", LEISURE, "manual"),
        ("CLUBE MAR", UNCATEGORIZED, "default"),
    ])
    .await;
    // The rule taught again and undone, with nothing by hand for it.
    let id = app.taught("CLUBE MAR", LEISURE).await;
    let undone = app.delete_rule(&id).await;
    assert_eq!(undone, json!({ "changed_count": 1 }));
}

// Behavior 5: five descriptions at most, and all of them counted.
#[tokio::test]
async fn sp008_only_some_of_the_descriptions_left_are_named() {
    let names = ["G", "F", "E", "D", "C", "B", "A"].map(|it| format!("CLUBE {it}"));
    let movements: Vec<_> = names.iter().map(|name| (name.as_str(), -100)).collect();
    let app = Teaching::with(&movements).await;
    for name in &names {
        app.correct(name, LEISURE).await;
    }
    let id = app.taught("CLUBE", LEISURE).await;
    let told = app.delete_rule(&id).await["left_by_hand"].clone();
    assert_eq!(told["transaction_count"], 7);
    let five = ["CLUBE A", "CLUBE B", "CLUBE C", "CLUBE D", "CLUBE E"];
    assert_eq!(told["examples"], left(&five.map(|it| (it, 1)))["examples"]);
}
