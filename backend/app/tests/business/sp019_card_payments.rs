//! SP-019/TC-6 and TC-7: the payments of a card whose purchases may not be
//! here, told without blaming a card that nobody is sure of. Invented files
//! built by the test.

use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp003_import::{body, mapping_shown, Importing};
use crate::sp003_upload::new_account_of;
use crate::sp004_contract::SUMMARY;
use crate::sp020_contract::{category_address, CATEGORIES};

const BILL: &str = "VIS PAGAMENTO CARTAO DE CREDITO";
const RECEIVED: &str = "PAGAMENTO CARTAO DE CREDITO";

type Payment<'a> = (&'a str, i64);

struct Accounts {
    app: Importing,
    checking: String,
    card: String,
}

impl Accounts {
    /// A checking account with these bills, and a card with purchases from 10
    /// January to 30 April and these payments received.
    async fn start(bills: &[Payment<'_>], received: &[Payment<'_>]) -> Self {
        let mut app = Importing::start().await;
        let checking = app.account.clone();
        let file = bills
            .iter()
            .fold(Statement::checking(), |file, (date, cents)| {
                file.movement(date, BILL, -cents)
            });
        app.import_as_proposed(file.exported()).await;
        let card = new_account_of(&app.running, "Cartão", "credit_card").await;
        app.account = card.clone();
        let accounts = Accounts {
            app,
            checking,
            card,
        };
        accounts
            .import_card(&["30-04-2026", "10-01-2026"], received)
            .await;
        accounts
    }

    /// Into the account chosen in `app`.
    async fn import_card(&self, purchases: &[&str], received: &[Payment<'_>]) {
        let file = purchases.iter().fold(Statement::card(), |file, date| {
            file.movement(date, "LOJA INVENTADA", 1_000)
        });
        let file = received
            .iter()
            .fold(file, |file, (date, cents)| {
                file.movement(date, RECEIVED, -cents)
            })
            .exported();
        let preview = self.app.preview(file.clone(), None).await;
        let mut chosen = mapping_shown(&preview).clone();
        chosen["positive_is_spending"] = json!(true);
        self.app.import_confirmed(file, &chosen).await;
    }

    async fn told(&self, query: &str) -> Value {
        let answer = self.app.running.get(&format!("{SUMMARY}?{query}")).await;
        answer.assert_status_ok();
        body(&answer)["older_card_payments"].clone()
    }
}

/// Told without naming a card.
fn unsure(count: u32, cents: i64) -> Value {
    json!({ "transaction_count": count, "total_cents": cents })
}

// SP-019/TC-6
#[tokio::test]
async fn sp019_tc6_a_second_empty_card_does_not_silence_the_note() {
    let mut all = Accounts::start(&[("15-12-2025", 20_000), ("15-11-2025", 10_000)], &[]).await;
    let sure = json!({
        "card_account_id": all.card, "card_account_name": "Cartão",
        "card_first_movement_date": "2026-01-10",
        "transaction_count": 2, "total_cents": 30_000
    });
    assert_eq!(all.told("").await, sure);
    let second = new_account_of(&all.app.running, "Cartão 2", "credit_card").await;
    assert_eq!(all.told("").await, unsure(2, 30_000));
    // The period and the account still limit it.
    assert_eq!(all.told("from=2025-12&to=2025-12").await, unsure(1, 20_000));
    assert_eq!(all.told("from=2026-01").await, Value::Null);
    for account in [&all.checking, &all.card, &second] {
        let of_one = all.told(&format!("account_id={account}")).await;
        assert_eq!(of_one, unsure(2, 30_000));
    }

    // Older movements in the second card: the latest first movement decides.
    all.app.account = second;
    all.import_card(&["20-11-2025", "01-11-2025"], &[]).await;
    assert_eq!(all.told("").await, unsure(2, 30_000));
}

// SP-019/TC-6
#[tokio::test]
async fn sp019_tc6_the_bills_of_a_card_without_an_account_are_told_with_the_others() {
    let bills = [
        // Fifteen days or more before the last movement of the card, 30 April.
        ("16-04-2026", 1),
        ("15-04-2026", 7_000),
        ("20-03-2026", 30_000),
        ("15-03-2026", 6_000),
        ("15-02-2026", 5_000),
        ("15-12-2025", 20_000),
    ];
    let all = Accounts::start(&bills, &[("18-03-2026", 30_000)]).await;
    assert_eq!(all.told("").await, unsure(4, 38_000));
    // One of them alone would be older than the card: still nobody is sure.
    assert_eq!(all.told("to=2025-12").await, unsure(1, 20_000));
}

// SP-019/TC-6
#[tokio::test]
async fn sp019_tc6_when_every_bill_has_its_other_side_nothing_is_told() {
    let bills = [("20-03-2026", 30_000), ("20-02-2026", 25_000)];
    let received = [("18-03-2026", 30_000), ("18-02-2026", 25_000)];
    let mut all = Accounts::start(&bills, &received).await;
    assert_eq!(all.told("").await, Value::Null);

    // The other side may be on any of the cards.
    let mut two = Accounts::start(&bills, &received[..1]).await;
    assert_eq!(two.told("").await, unsure(1, 25_000));
    two.app.account = new_account_of(&two.app.running, "Cartão 2", "credit_card").await;
    two.import_card(&["01-02-2026"], &received[1..]).await;
    assert_eq!(two.told("").await, Value::Null);
    // A second card brings no doubt when nothing is missing.
    all.app.account = new_account_of(&all.app.running, "Cartão 2", "credit_card").await;
    assert_eq!(all.told("").await, Value::Null);
}

// QA of cycle 08, finding 1: since when a card has movements does not depend on
// what can be told of its bills.
#[tokio::test]
async fn sp019_an_account_tells_its_first_and_last_movement() {
    // Paid just before the card begins, booked just after: nobody is sure.
    let all = Accounts::start(&[("12-01-2026", 20_000)], &[]).await;
    assert_eq!(all.told("").await, unsure(1, 20_000));
    let empty = new_account_of(&all.app.running, "Cartão 2", "credit_card").await;
    let accounts = body(&all.app.running.get("/api/accounts").await);
    let dates_of = |id: &str| {
        let mut accounts = accounts.as_array().unwrap().iter();
        let account = accounts.find(|one| one["id"] == id).unwrap();
        ["first_movement_date", "last_movement_date"].map(|name| account.get(name).cloned())
    };
    let days = |first: &str, last: &str| [Some(json!(first)), Some(json!(last))];
    assert_eq!(dates_of(&all.card), days("2026-01-10", "2026-04-30"));
    assert_eq!(dates_of(&all.checking), days("2026-01-12", "2026-01-12"));
    assert_eq!(dates_of(&empty), [None, None]);
}

// SP-019/TC-7: the name is changed in the store, because the operation is of
// SP-008.
#[tokio::test]
async fn sp019_tc7_the_category_is_found_whatever_its_name() {
    let all = Accounts::start(&[("15-12-2025", 20_000)], &[]).await;
    let before = all.told("").await;
    assert_eq!(before["transaction_count"], 1);
    let run = |sql: &str| all.app.store().execute_batch(sql).unwrap();
    let is_starting = "normalized_name = 'pagamento do cartao de credito'";
    run(&format!(
        "UPDATE categories SET name = 'Fatura', normalized_name = 'fatura' WHERE {is_starting}"
    ));
    assert_eq!(all.told("").await, before);

    // The starting rules point at another category, of kind internal transfer.
    let other = "(SELECT id FROM categories WHERE name = 'Transferência entre contas próprias')";
    let bills = "category_id = (SELECT id FROM categories WHERE name = 'Fatura')";
    run(&format!(
        "UPDATE rules SET category_id = {other} WHERE {bills};
         UPDATE category_assignments SET category_id = {other} WHERE {bills};"
    ));
    assert_eq!(all.told("").await, before);

    // One of another kind has no payments between accounts.
    run(&format!(
        "UPDATE rules SET category_id = (SELECT id FROM categories WHERE name = 'Compras')
         WHERE category_id = {other} AND origin = 'starting';
         UPDATE category_assignments
         SET category_id = (SELECT id FROM categories WHERE name = 'Compras')
         WHERE category_id = {other};"
    ));
    assert_eq!(all.told("").await, Value::Null);
}

// Behavior 7: her own rule says nothing about which category is the one.
#[tokio::test]
async fn sp019_a_rule_of_her_own_does_not_make_a_category_of_card_payments() {
    let all = Accounts::start(&[("15-12-2025", 20_000)], &[]).await;
    all.app
        .store()
        .execute_batch(
            "UPDATE categories SET name = 'Fatura', normalized_name = 'fatura'
             WHERE normalized_name = 'pagamento do cartao de credito';
             UPDATE rules SET origin = 'own'
             WHERE category_id = (SELECT id FROM categories WHERE name = 'Fatura');",
        )
        .unwrap();
    assert_eq!(all.told("").await, Value::Null);
}

// SP-008/TC-3 and Behavior 6: a new name changes nothing; another kind does
// what its confirmation says.
#[tokio::test]
async fn sp008_tc3_a_renamed_category_of_card_payments_keeps_the_note() {
    let all = Accounts::start(&[("15-12-2025", 20_000), ("15-11-2025", 10_000)], &[]).await;
    let running = &all.app.running;
    let before = all.told("").await;
    assert_eq!(before["transaction_count"], 2);
    assert_eq!(before["total_cents"], 30_000);
    let categories = body(&running.get(CATEGORIES).await);
    let mut categories = categories.as_array().unwrap().iter();
    let name = "Pagamento do cartão de crédito";
    let category = categories.find(|one| one["name"] == name).unwrap();
    let address = category_address(category["id"].as_str().unwrap());
    let change = async |change: Value| {
        let changed = running.patch(&address, &change).await;
        changed.assert_status_ok();
    };
    change(json!({ "name": "Fatura" })).await;
    assert_eq!(all.told("").await, before);
    change(json!({ "kind": "spending" })).await;
    assert_eq!(all.told("").await, Value::Null);
    let summary = body(&running.get(SUMMARY).await);
    // The bills count now, beside the two purchases.
    assert_eq!(summary["spending_cents"], 32_000);
    change(json!({ "kind": "internal_transfer" })).await;
    assert_eq!(all.told("").await, before);
}
