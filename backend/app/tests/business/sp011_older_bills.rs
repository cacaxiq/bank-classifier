//! QA of cycle 07, finding 3: the payments of the card whose purchases were
//! never imported. Invented files built by the test.

use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp003_import::{body, Importing};
use crate::sp003_upload::{new_account, new_account_of};
use crate::sp004_contract::SUMMARY;

const BILL: &str = "VIS PAGAMENTO CARTAO DE CREDITO";
const RECEIVED: &str = "PAGAMENTO CARTAO DE CREDITO";

/// A card from 10 March with a payment on the 20th, and a checking account.
struct Accounts {
    app: Importing,
    checking: String,
    card: String,
}

impl Accounts {
    async fn start(payments: &[(&str, i64)]) -> Self {
        let mut app = Importing::start().await;
        let checking = app.account.clone();
        let statement = payments
            .iter()
            .fold(Statement::checking(), |file, (date, cents)| {
                file.movement(date, BILL, -cents)
            })
            .movement("01-01-2026", "LOJA INVENTADA", -100);
        app.import_as_proposed(statement.exported()).await;
        let card = new_account_of(&app.running, "Cartão", "credit_card").await;
        app.account = card.clone();
        Accounts {
            app,
            checking,
            card,
        }
    }

    async fn import_card(&self) {
        let purchases = (10..16).fold(Statement::card(), |file, day| {
            file.movement(&format!("{day}-03-2026"), "LOJA INVENTADA", 1_000)
        });
        let file = purchases.movement("20-03-2026", RECEIVED, -30_000);
        self.app.import_as_proposed(file.exported()).await;
    }

    async fn older(&self, query: &str) -> Option<Value> {
        let answer = self.app.running.get(&format!("{SUMMARY}?{query}")).await;
        answer.assert_status_ok();
        body(&answer).get("older_card_payments").cloned()
    }

    fn told(&self, count: u32, cents: i64) -> Option<Value> {
        Some(json!({
            "card_account_id": self.card, "card_account_name": "Cartão",
            "card_first_movement_date": "2026-03-10",
            "transaction_count": count, "total_cents": cents
        }))
    }
}

#[tokio::test]
async fn sp011_older_payments_are_counted_and_the_paired_one_is_not() {
    let all = Accounts::start(&[
        ("28-03-2026", 30_000),
        ("15-02-2026", 20_000),
        ("15-01-2026", 10_000),
    ])
    .await;
    assert_eq!(all.older("").await, None, "a card without a movement");
    all.import_card().await;
    assert_eq!(all.older("").await, all.told(2, 30_000));

    // Of the period and the account asked.
    let february = "from=2026-02&to=2026-02";
    assert_eq!(all.older(february).await, all.told(1, 20_000));
    assert_eq!(all.older("from=2026-03").await, None);
    let of = |account: &str| format!("account_id={account}");
    assert_eq!(all.older(&of(&all.checking)).await, all.told(2, 30_000));
    assert_eq!(all.older(&of(&all.card)).await, all.told(2, 30_000));
    let other = new_account(&all.app.running, "Poupança").await;
    assert_eq!(all.older(&of(&other)).await, None);
}

#[tokio::test]
async fn sp011_without_an_older_payment_nothing_is_told() {
    let all = Accounts::start(&[("28-03-2026", 30_000)]).await;
    all.import_card().await;
    assert_eq!(all.older("").await, None);

    // Of the period of the card, without its other side: not older.
    let all = Accounts::start(&[("12-03-2026", 999), ("10-03-2026", 888)]).await;
    all.import_card().await;
    assert_eq!(all.older("").await, None);
}

// The bank may book it first in the checking account.
#[tokio::test]
async fn sp011_a_payment_with_its_other_side_on_the_card_is_not_older() {
    let all = Accounts::start(&[("08-03-2026", 30_000)]).await;
    all.import_card().await;
    assert_eq!(all.older("").await, None);
    // One side of the card is of one payment only: the one that comes after it.
    let all = Accounts::start(&[("28-03-2026", 30_000), ("08-03-2026", 30_000)]).await;
    all.import_card().await;
    assert_eq!(all.older("").await, all.told(1, 30_000));
}

#[tokio::test]
async fn sp011_with_two_cards_nobody_knows_whose_payment_it_is() {
    // Told without naming a card since SP-019.
    let unsure = Some(json!({ "transaction_count": 1, "total_cents": 20_000 }));
    let all = Accounts::start(&[("15-02-2026", 20_000)]).await;
    all.import_card().await;
    assert_eq!(all.older("").await, all.told(1, 20_000));
    new_account_of(&all.app.running, "Cartão 2", "credit_card").await;
    assert_eq!(all.older("").await, unsure);
    let of_the_card = format!("account_id={}", all.card);
    assert_eq!(all.older(&of_the_card).await, unsure);
}
