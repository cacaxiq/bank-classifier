//! SP-021, Behavior 1 to 3: the bill that proves that the statement of a card
//! is old, which movements are payments of a card, and a month without the
//! checking account. Invented movements.

use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::Running;
use crate::sp003_import::{body, mapping_shown, Importing};
use crate::sp003_upload::new_account_of;
use crate::sp004_contract::SUMMARY;
use crate::sp019_contract::EVOLUTION;
use crate::sp020_behind::{bought, paid, told, Reports, Row, BILL, CARD, CHECKING, NONE, SECOND};
use crate::sp020_contract::{category_address, CATEGORIES};

/// The other side of a bill, on the card.
fn received(date: &str) -> Row<'_> {
    (CARD, date, BILL, 5_000)
}

/// TC-1: a checking account until 31 August and a card until 27 July, with the
/// bills until July answered; `more` is what else there is.
async fn both_brought_together(more: &[Row<'_>]) -> Reports {
    let mut rows = vec![
        bought(CHECKING, "2026-01-02"),
        bought(CARD, "2026-01-03"),
        paid("2026-06-05"),
        received("2026-06-04"),
        paid("2026-07-05"),
        received("2026-07-04"),
        bought(CARD, "2026-07-27"),
        bought(CHECKING, "2026-08-31"),
    ];
    rows.extend(more);
    let reports = Reports::with(&rows).await;
    reports.bring_again(CHECKING, "2026-09-01");
    reports.bring_again(CARD, "2026-09-01");
    reports
}

/// The date of the bill that is told for each account behind.
async fn proofs(reports: &Reports) -> Vec<Option<String>> {
    let behind = reports.behind("").await;
    let date = |one: &Value| Some(one.get("unmatched_payment_date")?.as_str()?.to_string());
    behind.iter().map(date).collect()
}

// SP-021/TC-1 (API side)
#[tokio::test]
async fn sp021_tc1_a_bill_without_its_other_side_proves_that_the_card_is_old() {
    let reports = both_brought_together(&[paid("2026-08-05")]).await;
    let expected = json!({
        "account_id": reports.ledger.accounts[CARD], "account_name": "Cartão",
        "account_type": "credit_card", "last_movement_date": "2026-07-27",
        "in_doubt_from": "2026-08", "unmatched_payment_date": "2026-08-05"
    });
    for query in ["", "from=2026-08&to=2026-08", "from=2026-01&to=2026-08"] {
        let behind = reports.behind(query).await;
        assert_eq!(behind, std::slice::from_ref(&expected), "{query}");
    }
    assert_eq!(reports.told("from=2026-07&to=2026-07").await, NONE);
}

// SP-021/TC-2
#[tokio::test]
async fn sp021_tc2_the_bill_is_fifteen_days_before_the_checking_account_ends() {
    let expected = [told(CARD, "2026-07-27", "2026-08")];
    for (bills, proof) in [
        (&["2026-08-16"][..], Some("2026-08-16")),
        (&["2026-08-17"], None),
        // The first day after the card ends, and the day it ends.
        (&["2026-07-28"], Some("2026-07-28")),
        (&["2026-07-27"], None),
        // The latest of those that prove it.
        (
            &["2026-08-01", "2026-08-05", "2026-08-17"],
            Some("2026-08-05"),
        ),
        (&[], None),
    ] {
        let more: Vec<_> = bills.iter().map(|date| paid(date)).collect();
        let reports = both_brought_together(&more).await;
        let is_told = &expected[..usize::from(proof.is_some())];
        assert_eq!(reports.told("").await, is_told, "{bills:?}");
        let dates: Vec<_> = proof.iter().map(|date| Some(date.to_string())).collect();
        assert_eq!(proofs(&reports).await, dates, "{bills:?}");
    }

    // The holidays: both complete, 13 days without a purchase.
    let whole = both_brought_together(&[
        bought(CARD, "2026-08-18"),
        paid("2026-08-05"),
        received("2026-08-04"),
    ])
    .await;
    assert_eq!(whole.told("").await, NONE);
}

// SP-021, Behavior 1: the date is there also when the card would be told
// without it, and only then.
#[tokio::test]
async fn sp021_the_bill_is_told_whatever_else_says_that_the_card_is_behind() {
    // Told by the time only: 41 days.
    let far = [bought(CARD, "2026-07-21"), bought(CHECKING, "2026-08-31")];
    assert_eq!(proofs(&Reports::with(&far).await).await, [None]);
    let with_a_bill = [far[0], far[1], paid("2026-08-10")];
    let reports = Reports::with(&with_a_bill).await;
    assert_eq!(proofs(&reports).await, [Some("2026-08-10".to_string())]);
    // Six days without a movement are no stop, whatever was paid.
    let near = [
        bought(CARD, "2026-08-25"),
        paid("2026-08-10"),
        bought(CHECKING, "2026-08-31"),
    ];
    assert_eq!(Reports::with(&near).await.told("").await, NONE);
    // Given up long ago: a bill just after it proves no use.
    let given_up = [
        bought(CARD, "2026-03-01"),
        paid("2026-03-20"),
        bought(CHECKING, "2026-08-31"),
    ];
    assert_eq!(Reports::with(&given_up).await.told("").await, NONE);
    // A checking account that ends first is told without a bill.
    let checking = [
        bought(CHECKING, "2026-06-30"),
        paid("2026-06-10"),
        bought(SECOND, "2026-08-31"),
        bought(CARD, "2026-06-01"),
    ];
    let reports = Reports::with(&checking).await;
    let behind = reports.behind("").await;
    let of_checking = |one: &&Value| one["account_type"] == "checking";
    let account = behind.iter().find(of_checking).unwrap();
    assert!(account.get("unmatched_payment_date").is_none());
}

// SP-021, Behavior 1: the bill cannot be given to one of several cards.
#[tokio::test]
async fn sp021_a_bill_proves_it_for_each_card_that_stopped() {
    let rows = |second_ends| {
        [
            bought(CARD, "2026-01-03"),
            bought(CARD, "2026-08-10"),
            bought(SECOND, "2026-01-05"),
            bought(SECOND, second_ends),
            paid("2026-08-15"),
            bought(CHECKING, "2026-08-31"),
        ]
    };
    for (second_ends, expected) in [
        ("2026-08-12", vec![CARD, SECOND]),
        // It goes on: the bill can be of it, and the other one is told.
        ("2026-08-30", vec![CARD]),
        // The bill is of before it stopped.
        ("2026-08-20", vec![CARD]),
    ] {
        let reports = Reports::with(&rows(second_ends)).await;
        reports.make_a_card(SECOND);
        for account in [CHECKING, CARD, SECOND] {
            reports.bring_again(account, "2026-09-01");
        }
        let told: Vec<_> = reports
            .told("")
            .await
            .into_iter()
            .map(|one| one.0)
            .collect();
        assert_eq!(told, expected, "{second_ends}");
        let proof = Some("2026-08-15".to_string());
        assert_eq!(proofs(&reports).await, vec![proof; expected.len()]);
    }
}

// SP-021/TC-3 (API side)
#[tokio::test]
async fn sp021_tc3_only_the_statement_that_has_it_ends_the_warning() {
    let reports = both_brought_together(&[paid("2026-08-05")]).await;
    let expected = [told(CARD, "2026-07-27", "2026-08")];
    reports.bring_again(CARD, "2026-09-10");
    assert_eq!(reports.told("").await, expected);
    assert_eq!(proofs(&reports).await, [Some("2026-08-05".to_string())]);

    let whole = [
        paid("2026-08-05"),
        received("2026-08-04"),
        bought(CARD, "2026-08-31"),
    ];
    assert_eq!(both_brought_together(&whole).await.told("").await, NONE);
}

const TRANSFER: &str = "TRF PARA A POUPANCA INVENTADA";
const CARD_PAYMENT: &str = "Pagamento do cartão de crédito";
const OWN_ACCOUNTS: &str = "Transferência entre contas próprias";

/// TC-4: seven bills with their other side and seven transfers to a savings
/// account, both already where they belong; `alone` is one more bill.
async fn bills_and_transfers(transfers_in: &str, alone: bool) -> Importing {
    let mut app = Importing::start().await;
    let days: Vec<_> = (1..=7).map(|month| format!("10-{month:02}-2026")).collect();
    let mut file = Statement::checking().movement("31-07-2026", "LOJA INVENTADA", -100);
    let mut card = Statement::card().movement("30-07-2026", "LOJA INVENTADA", 100);
    for (day, cents) in days.iter().rev().zip(20_001_i64..) {
        file = file
            .movement(day, "VIS PAGAMENTO CARTAO DE CREDITO", -cents)
            .movement(day, TRANSFER, -5_000);
        card = card.movement(day, "PAGAMENTO CARTAO DE CREDITO", -cents);
    }
    if alone {
        file = file.movement("09-03-2026", "VIS PAGAMENTO CARTAO DE CREDITO", -33_300);
    }
    app.import_as_proposed(file.exported()).await;
    app.account = new_account_of(&app.running, "Cartão", "credit_card").await;
    let card = card
        .movement("01-01-2026", "LOJA INVENTADA", 100)
        .exported();
    let preview = app.preview(card.clone(), None).await;
    let mut chosen = mapping_shown(&preview).clone();
    chosen["positive_is_spending"] = json!(true);
    app.import_confirmed(card, &chosen).await;

    if transfers_in != OWN_ACCOUNTS {
        let own = json!({ "name": transfers_in, "kind": "internal_transfer" });
        let created = app.running.post(CATEGORIES, &own).await;
        created.assert_status_success();
    }
    app.store()
        .execute(
            "UPDATE category_assignments
             SET source = 'manual', rule_id = NULL,
                 category_id = (SELECT id FROM categories WHERE name = ?1)
             WHERE transaction_id IN (SELECT id FROM transactions WHERE description = ?2)",
            [transfers_in, TRANSFER],
        )
        .unwrap();
    app
}

async fn category(running: &Running, name: &str) -> String {
    let categories = body(&running.get(CATEGORIES).await);
    let mut categories = categories.as_array().unwrap().iter();
    let found = categories.find(|one| one["name"] == name).unwrap();
    found["id"].as_str().unwrap().into()
}

/// Joins a category into another one, with its rules.
async fn join(running: &Running, from: &str, into: &str) {
    let (from, into) = (category(running, from).await, category(running, into).await);
    let address = format!("{}?move_to={into}", category_address(&from));
    running.delete(&address).await.assert_status_ok();
}

/// The bills without their other side and the cards behind.
async fn missing(running: &Running) -> [Value; 2] {
    let summary = body(&running.get(SUMMARY).await);
    let evolution = body(&running.get(EVOLUTION).await);
    ["older_card_payments", "accounts_behind"].map(|name| {
        assert_eq!(summary[name], evolution[name]);
        summary[name].clone()
    })
}

// SP-021/TC-4
#[tokio::test]
async fn sp021_tc4_joining_the_card_payments_makes_no_bill_of_a_transfer() {
    for transfers_in in [OWN_ACCOUNTS, "As minhas poupanças"] {
        for alone in [false, true] {
            let app = bills_and_transfers(transfers_in, alone).await;
            let expected = match alone {
                true => json!({ "transaction_count": 1, "total_cents": 33_300 }),
                false => Value::Null,
            };
            let expected = [expected, json!([])];
            assert_eq!(missing(&app.running).await, expected, "{transfers_in}");
            join(&app.running, CARD_PAYMENT, transfers_in).await;
            assert_eq!(missing(&app.running).await, expected, "{transfers_in}");
        }
    }
}

// SP-021, Behavior 2: what is accepted, and what a card says.
#[tokio::test]
async fn sp021_the_name_and_the_card_decide_without_the_text() {
    // Another wording, put there by hand: told while the category has its name.
    let app = bills_and_transfers(OWN_ACCOUNTS, true).await;
    let rewrite = |text: &str, account_type: &str| {
        app.store()
            .execute(
                "UPDATE transactions SET description = ?1, normalized_description = lower(?1)
                 WHERE description LIKE '%PAGAMENTO CARTAO%' AND account_id IN
                     (SELECT id FROM accounts WHERE type = ?2)",
                [text, account_type],
            )
            .unwrap()
    };
    // The other side answers whatever it says.
    assert_eq!(rewrite("RECEBIDO COM OUTRAS PALAVRAS", "credit_card"), 7);
    let one = json!({ "transaction_count": 1, "total_cents": 33_300 });
    assert_eq!(missing(&app.running).await[0], one);
    let address = category_address(&category(&app.running, CARD_PAYMENT).await);
    let rename = async |name: &str| {
        let renamed = app.running.patch(&address, &json!({ "name": name })).await;
        renamed.assert_status_ok();
    };
    rename("Fatura").await;
    assert_eq!(missing(&app.running).await[0], one);
    assert_eq!(rewrite("DEBITO DA FATURA", "checking"), 8);
    assert_eq!(missing(&app.running).await[0], Value::Null);
    rename(CARD_PAYMENT).await;
    assert_eq!(missing(&app.running).await[0], one);
}

fn several(account: usize, month: &str, count: usize) -> Vec<Row<'_>> {
    vec![(account, month, (1, 11), -100); count]
}

// SP-021/TC-5 (API side)
#[tokio::test]
async fn sp021_tc5_a_forgotten_month_of_the_checking_account_is_told() {
    let april = |count| several(CHECKING, "2026-04-10", count);
    let june = |count| several(CHECKING, "2026-06-10", count);
    let card = || vec![bought(CARD, "2026-04-02"), bought(CARD, "2026-05-10")];
    let half = |account, month| several(account, month, 3);
    for (rows, query, expected) in [
        (vec![april(5), june(5)], "", &["2026-05"][..]),
        (vec![april(4), june(5)], "", &[]),
        (vec![april(5), june(4)], "", &[]),
        // The card alone is no statement of the checking account.
        (vec![april(5)], "from=2026-04&to=2026-06", &[]),
        // Each account has less than five, together they have six.
        (
            vec![
                half(CHECKING, "2026-04-10"),
                half(SECOND, "2026-04-11"),
                june(5),
            ],
            "",
            &["2026-05"],
        ),
        // Accepted: only one of the two was forgotten.
        (
            vec![april(5), june(5), vec![bought(SECOND, "2026-05-20")]],
            "",
            &[],
        ),
        // The months around it are not in the range.
        (
            vec![april(5), june(5)],
            "from=2026-05&to=2026-05",
            &["2026-05"],
        ),
        (vec![april(5), june(5)], "from=2026-06&to=2026-08", &[]),
        // Three months in a row.
        (
            vec![several(CHECKING, "2026-02-10", 5), june(5)],
            "from=2026-01&to=2026-07",
            &["2026-03", "2026-04", "2026-05"],
        ),
        // Savings, one movement each quarter.
        (
            vec![
                several(CHECKING, "2026-01-31", 1),
                several(CHECKING, "2026-04-30", 1),
                several(CHECKING, "2026-07-31", 1),
            ],
            "",
            &[],
        ),
        // A far, isolated one.
        (
            vec![several(CHECKING, "2025-06-10", 1), april(5), june(5)],
            "",
            &["2026-05"],
        ),
    ] {
        let rows: Vec<_> = rows.into_iter().flatten().chain(card()).collect();
        let reports = Reports::with(&rows).await;
        let evolution = reports.get(&format!("{EVOLUTION}?{query}")).await;
        let told = &evolution["months_without_checking"];
        assert_eq!(*told, json!(expected), "{query} {}", rows.len());
        for account in &reports.ledger.accounts {
            let of_one = format!("{EVOLUTION}?account_id={account}&{query}");
            let of_one = reports.get(&of_one).await;
            assert_eq!(of_one["months_without_checking"], json!([]));
        }
    }
}
