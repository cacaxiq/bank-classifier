//! S-005/AC-1, AC-3 to AC-6, AC-8, AC-9 (API side) and SP-011/TC-1: with a
//! checking account and a card, everything counts once. Invented files built
//! by the test, imported as the preview proposes.

use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp003_import::{body, mapping_shown, Importing};
use crate::sp003_upload::{new_account, new_account_of};
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::category_of;

const BILL: &str = "Pagamento do cartão de crédito";

/// The application with a checking account and a card.
struct Accounts {
    app: Importing,
    checking: String,
    card: String,
}

impl Accounts {
    async fn start() -> Self {
        let app = Importing::start().await;
        let card = new_account_of(&app.running, "Cartão", "credit_card").await;
        Accounts {
            checking: app.account.clone(),
            app,
            card,
        }
    }

    async fn import(&mut self, account: &str, file: Statement) {
        self.app.account = account.to_string();
        let file = file.exported();
        let preview = self.app.preview(file.clone(), None).await;
        let mut chosen = mapping_shown(&preview).clone();
        // A few rows do not tell the sign: she says it.
        if preview["sign_undecided"] == true {
            chosen["positive_is_spending"] = json!(true);
        }
        self.app.import(file, &chosen).await;
    }

    async fn get(&self, address: &str) -> Value {
        let answer = self.app.running.get(address).await;
        answer.assert_status_ok();
        body(&answer)
    }

    async fn summary(&self, query: &str) -> Value {
        self.get(&format!("{SUMMARY}?{query}")).await
    }

    /// Income and spending of a month, in cents.
    async fn totals(&self, month: &str) -> [i64; 2] {
        let summary = self.summary(&format!("from={month}&to={month}")).await;
        ["income_cents", "spending_cents"].map(|name| summary[name].as_i64().unwrap())
    }

    async fn items(&self, query: &str) -> Vec<Value> {
        let page = self.get(&format!("{TRANSACTIONS}?{query}")).await;
        page["items"].as_array().unwrap().clone()
    }

    /// Sets by hand the category of every movement with this description.
    async fn correct(&self, description: &str, category: &str) {
        let categories = self.get("/api/categories").await;
        let mut categories = categories.as_array().unwrap().iter();
        let category = categories.find(|one| one["name"] == category).unwrap();
        for item in self.items("").await {
            if item["description"] == description {
                let address = category_of(item["id"].as_str().unwrap());
                let input = json!({ "category_id": category["id"] });
                let answer = self.app.running.put(&address, &input).await;
                answer.assert_status_ok();
            }
        }
    }
}

// S-005/AC-1: several accounts of each type, each with its own mapping.
#[tokio::test]
async fn s005_ac1_accounts_of_both_types_keep_their_own_files_and_mapping() {
    let mut all = Accounts::start().await;
    let (checking, card) = (all.checking.clone(), all.card.clone());
    new_account(&all.app.running, "Conta à ordem 2").await;
    let card_2 = new_account_of(&all.app.running, "Cartão 2", "credit_card").await;
    let purchase = |text: &str| Statement::card().movement("05-03-2026", text, 100);
    let shop = Statement::checking().movement("05-03-2026", "LOJA", -100);
    all.import(&checking, shop).await;
    all.import(&card, purchase("LOJA").movement("04-03-2026", "LOJA", 100))
        .await;
    all.import(&card_2, purchase("OUTRA LOJA")).await;
    let accounts = all.get("/api/accounts").await;
    let told: Vec<_> = accounts
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["name"].as_str().unwrap(),
                one["type"].as_str().unwrap(),
                one["has_mapping"].as_bool().unwrap(),
                one["transaction_count"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("Cartão", "credit_card", true, 2),
            ("Cartão 2", "credit_card", true, 1),
            ("Conta à ordem", "checking", true, 1),
            ("Conta à ordem 2", "checking", false, 0),
        ]
    );
}

// S-005/AC-3
#[tokio::test]
async fn s005_ac3_the_bill_paid_from_the_checking_account_is_an_internal_transfer() {
    let mut all = Accounts::start().await;
    let file = Statement::checking().movement("10-03-2026", "PAGAMENTO CARTAO CREDITO", -30_000);
    all.import(&all.checking.clone(), file).await;
    let item = &all.items("").await[0];
    assert_eq!(item["category_name"], BILL);
    assert_eq!(item["category_kind"], "internal_transfer");
    assert_eq!(item["amount_cents"], -30_000);
    assert_eq!(all.totals("2026-03").await, [0, 0]);
}

// S-005/AC-4 and AC-5
#[tokio::test]
async fn s005_ac4_ac5_purchases_count_and_neither_side_of_the_bill_does() {
    let mut all = Accounts::start().await;
    let card = Statement::card()
        .movement("20-03-2026", "COMPRA CONTINENTE", 18_000)
        .movement("12-03-2026", "LOJA INVENTADA", 12_000)
        .movement("02-03-2026", "PAGAMENTO CARTAO DE CREDITO", -30_000);
    let checking = Statement::checking()
        .movement("25-03-2026", "TRF DE VENCIMENTO", 150_000)
        .movement("15-03-2026", "DD MEO", -20_000)
        .movement("10-03-2026", "OUTRA LOJA INVENTADA", -50_000)
        .movement("04-03-2026", "VIS PAGAMENTO CARTAO DE CREDITO", -30_000);
    all.import(&all.checking.clone(), checking).await;
    all.import(&all.card.clone(), card).await;

    assert_eq!(all.totals("2026-03").await, [150_000, 100_000]);
    let summary = all.summary("from=2026-03&to=2026-03").await;
    assert_eq!(
        summary["internal_transfers"],
        json!({ "transaction_count": 2, "in_cents": 30_000, "out_cents": 30_000 })
    );
    // The list behind the total says the same.
    let page = all
        .get(&format!("{TRANSACTIONS}?counted_as=spending"))
        .await;
    assert_eq!(page["total_count"], 4);
    assert_eq!(page["sum_cents"], -100_000);
    let page = all
        .get(&format!("{TRANSACTIONS}?counted_as=internal_transfer"))
        .await;
    assert_eq!(page["total_count"], 2);
    assert_eq!(page["sum_cents"], 0);
}

// Behavior 4: a payment left in a spending category is counted.
#[tokio::test]
async fn sp011_the_kind_of_the_category_decides_and_nothing_else() {
    let mut all = Accounts::start().await;
    let card = Statement::card().movement("20-03-2026", "LOJA INVENTADA", 30_000);
    let checking = Statement::checking().movement("28-03-2026", "PAG VISA", -30_000);
    all.import(&all.card.clone(), card).await;
    all.import(&all.checking.clone(), checking).await;
    assert_eq!(all.totals("2026-03").await, [0, 60_000]);
    all.correct("PAG VISA", BILL).await;
    assert_eq!(all.totals("2026-03").await, [0, 30_000]);
}

// S-005/AC-6
#[tokio::test]
async fn s005_ac6_a_transfer_between_own_accounts_changes_no_total() {
    let mut all = Accounts::start().await;
    let savings = new_account(&all.app.running, "Poupança").await;
    let from = Statement::checking()
        .movement("10-03-2026", "LOJA INVENTADA", -1_000)
        .movement("09-03-2026", "TRF P/ POUPANCA INVENTADA", -50_000);
    let to = Statement::checking()
        .movement("10-03-2026", "JURO INVENTADO", -100)
        .movement("09-03-2026", "TRF DE CONTA INVENTADA", 50_000);
    all.import(&all.checking.clone(), from).await;
    all.import(&savings, to).await;
    for text in ["TRF P/ POUPANCA INVENTADA", "TRF DE CONTA INVENTADA"] {
        all.correct(text, "Transferência entre contas próprias")
            .await;
    }
    assert_eq!(all.totals("2026-03").await, [0, 1_100]);
}

// S-005/AC-8
#[tokio::test]
async fn s005_ac8_a_refund_on_the_card_reduces_the_spending_of_its_category() {
    let mut all = Accounts::start().await;
    let card = Statement::card()
        .movement("20-03-2026", "COMPRA CONTINENTE", 10_000)
        .movement("21-03-2026", "LOJA INVENTADA", 500)
        .movement("22-03-2026", "DEVOLVIDO INVENTADO", -2_000);
    all.import(&all.card.clone(), card).await;
    assert_eq!(all.totals("2026-03").await, [2_000, 10_500]);
    all.correct("DEVOLVIDO INVENTADO", "Supermercado").await;
    assert_eq!(all.totals("2026-03").await, [0, 8_500]);
    let summary = all.summary("from=2026-03&to=2026-03").await;
    let lines = summary["spending_by_category"].as_array().unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["category_name"], "Supermercado");
    assert_eq!(lines[0]["total_cents"], 8_000);
}

// S-005/AC-9
#[tokio::test]
async fn s005_ac9_the_list_and_the_totals_are_of_all_accounts_or_of_one() {
    let mut all = Accounts::start().await;
    let (checking, card) = (all.checking.clone(), all.card.clone());
    let shops = Statement::card().movement("20-03-2026", "LOJA INVENTADA", 300);
    let other = Statement::checking().movement("21-03-2026", "OUTRA INVENTADA", -700);
    all.import(&card, shops).await;
    all.import(&checking, other).await;
    for (query, names, spending) in [
        (String::new(), &["Conta à ordem", "Cartão"][..], 1_000),
        (format!("account_id={card}"), &["Cartão"], 300),
        (format!("account_id={checking}"), &["Conta à ordem"], 700),
    ] {
        let items = all.items(&query).await;
        let of: Vec<_> = items
            .iter()
            .map(|one| one["account_name"].as_str().unwrap())
            .collect();
        assert_eq!(of, names);
        assert_eq!(all.summary(&query).await["spending_cents"], spending);
    }
}

// SP-011/TC-1
#[tokio::test]
async fn sp011_tc1_the_two_sides_of_the_bill_in_different_months_count_in_neither() {
    let mut all = Accounts::start().await;
    let card = Statement::card()
        .movement("30-03-2026", "LOJA INVENTADA", 1_500)
        .movement("25-03-2026", "PAGAMENTO CARTAO DE CREDITO", -30_000)
        .movement("20-03-2026", "LOJA INVENTADA", 2_500);
    let checking = Statement::checking()
        .movement("07-04-2026", "VIS PAGAMENTO CARTAO DE CREDITO", -30_000)
        .movement("02-04-2026", "OUTRA INVENTADA", -700);
    all.import(&all.card.clone(), card).await;
    all.import(&all.checking.clone(), checking).await;
    let bills: Vec<_> = all
        .items("counted_as=internal_transfer")
        .await
        .iter()
        .map(|one| {
            assert_eq!(one["category_name"], BILL);
            (
                one["account_name"].as_str().unwrap().to_string(),
                one["amount_cents"].as_i64().unwrap(),
            )
        })
        .collect();
    let bill = |account: &str, cents| (account.to_string(), cents);
    assert_eq!(
        bills,
        [bill("Conta à ordem", -30_000), bill("Cartão", 30_000)]
    );
    assert_eq!(all.totals("2026-03").await, [0, 4_000]);
    assert_eq!(all.totals("2026-04").await, [0, 700]);
}
