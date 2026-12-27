//! QA of cycle 07, finding 1: a file whose rows are already in another account
//! is not imported until the person confirms the account. Invented files built
//! by the test.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping_shown, Importing, IMPORT};
use crate::sp003_upload::{new_account, new_account_of};

const FOUND: &str = "found_in_other_account";

type Row<'a> = (&'a str, &'a str, i64);

fn written(file: Statement, rows: &[Row<'_>]) -> Vec<u8> {
    let add = |file: Statement, (date, text, cents): &Row<'_>| file.movement(date, text, *cents);
    rows.iter().fold(file, add).exported()
}

const MARCH: [Row<'_>; 6] = [
    ("20-03-2026", "TRF DE VENCIMENTO", 150_000),
    ("18-03-2026", "LOJA A", -1_000),
    ("17-03-2026", "LOJA B", -2_000),
    ("16-03-2026", "LOJA C", -3_000),
    ("15-03-2026", "LOJA D", -4_000),
    ("14-03-2026", "LOJA E", -5_000),
];

async fn preview(app: &mut Importing, account: &str, file: &[u8]) -> Value {
    app.account = account.to_string();
    app.preview(file.to_vec(), None).await
}

async fn import(app: &mut Importing, account: &str, file: &[u8]) {
    app.account = account.to_string();
    let preview = app.preview(file.to_vec(), None).await;
    assert!(preview.get(FOUND).is_none(), "a warning for {account}");
    app.import(file.to_vec(), mapping_shown(&preview)).await;
}

#[tokio::test]
async fn sp011_a_checking_file_in_the_card_account_is_stopped_until_confirmed() {
    let mut app = Importing::start().await;
    let checking = app.account.clone();
    let card = new_account_of(&app.running, "Cartão", "credit_card").await;
    let file = written(Statement::checking(), &MARCH);
    import(&mut app, &checking, &file).await;

    let shown = preview(&mut app, &card, &file).await;
    let import = &body(&app.running.get(IMPORT).await)["items"][0];
    let found = json!({ "account_id": checking, "account_name": "Conta à ordem",
                        "row_count": 6, "file_row_count": 6, "confirmation_required": true,
                        "import_id": import["id"], "import_file_name": "extrato março.csv",
                        "imported_at": import["imported_at"], "import_row_count": 6, "import_count": 1 });
    assert_eq!(shown[FOUND], found);
    let chosen = mapping_shown(&shown).clone();
    let form = || app.form(file.clone(), Some(&chosen));
    for form in [form(), form().add_text("other_account_confirmed", "false")] {
        let refused = app.running.post_form(IMPORT, form).await;
        assert_problem(&refused, StatusCode::CONFLICT, FOUND);
    }
    assert_eq!(app.count("imports"), 1);
    assert_eq!(app.count("transactions"), 6);
    assert_eq!(app.count("column_mappings"), 1);

    let confirmed = form().add_text("other_account_confirmed", "true");
    let answer = app.running.post_form(IMPORT, confirmed).await;
    answer.assert_status(StatusCode::CREATED);
    assert_eq!(body(&answer)["import"]["added_count"], 6);
    // What this account holds by now needs no other confirmation.
    let again = preview(&mut app, &card, &file).await;
    assert!(again.get(FOUND).is_none());
    app.import(file, &chosen).await;
}

// The sign read here may be the contrary of the one there.
#[tokio::test]
async fn sp011_a_file_is_recognised_with_the_other_sign_too() {
    let mut app = Importing::start().await;
    let checking = app.account.clone();
    let card = new_account_of(&app.running, "Cartão", "credit_card").await;
    let rows = MARCH.map(|(date, text, cents)| (date, text, -cents));
    let file = written(Statement::card(), &rows);
    import(&mut app, &card, &file).await;
    let shown = preview(&mut app, &checking, &file).await;
    assert_eq!(shown[FOUND]["account_id"], card);
    assert_eq!(shown[FOUND]["row_count"], 6);
    assert_eq!(shown["mostly_money_in"], true);

    let form = app
        .form(file.clone(), Some(mapping_shown(&shown)))
        .add_text("money_in_confirmed", "true");
    let refused = app.running.post_form(IMPORT, form).await;
    assert_problem(&refused, StatusCode::CONFLICT, FOUND);
    // Five parts: the two confirmations together.
    let form = app
        .form(file, Some(mapping_shown(&shown)))
        .add_text("money_in_confirmed", "true")
        .add_text("other_account_confirmed", "true");
    let answer = app.running.post_form(IMPORT, form).await;
    answer.assert_status(StatusCode::CREATED);
}

// While the sign is not decided the account can already be wrong.
#[tokio::test]
async fn sp011_a_short_file_of_another_account_is_told_before_the_sign() {
    let mut app = Importing::start().await;
    let checking = app.account.clone();
    let card = new_account_of(&app.running, "Cartão", "credit_card").await;
    let file = written(Statement::checking(), &MARCH[..2]);
    import(&mut app, &checking, &file).await;
    let shown = preview(&mut app, &card, &file).await;
    assert_eq!(shown["sign_undecided"], true);
    assert_eq!(shown[FOUND]["row_count"], 2);
}

#[tokio::test]
async fn sp011_overlapping_files_and_shared_payments_are_not_stopped() {
    let mut app = Importing::start().await;
    let checking = app.account.clone();
    let card = new_account_of(&app.running, "Cartão", "credit_card").await;
    let other = new_account(&app.running, "Poupança").await;
    import(&mut app, &checking, &written(Statement::checking(), &MARCH)).await;
    let mut april = MARCH.to_vec();
    april.insert(0, ("02-04-2026", "PAGAMENTO CARTAO DE CREDITO", -30_000));
    april.insert(0, ("03-04-2026", "PAGAMENTO CARTAO DE CREDITO", -10_000));
    import(&mut app, &checking, &written(Statement::checking(), &april)).await;

    // Only payments, on the same days and with the same text.
    let payments: [Row<'_>; 2] = [
        ("03-04-2026", "PAGAMENTO CARTAO DE CREDITO", -10_000),
        ("02-04-2026", "PAGAMENTO CARTAO DE CREDITO", -30_000),
    ];
    app.account = card.clone();
    let file = written(Statement::card(), &payments);
    let mut chosen = app.preview(file.clone(), None).await["proposed_mapping"].clone();
    chosen["positive_is_spending"] = json!(true);
    let shown = app.preview(file.clone(), Some(&chosen)).await;
    assert!(shown.get(FOUND).is_none());
    app.import_confirmed(file, &chosen).await;

    // Transfers between own accounts, the other side of each.
    let sent: [Row<'_>; 2] = [
        ("09-04-2026", "TRF POUPANCA", -500),
        ("08-04-2026", "TRF POUPANCA", -700),
    ];
    let received = sent.map(|(date, text, cents)| (date, text, -cents));
    import(&mut app, &checking, &written(Statement::checking(), &sent)).await;
    app.account = other;
    let file = written(Statement::checking(), &received);
    let shown = app.preview(file, None).await;
    assert!(shown.get(FOUND).is_none());
}

// More than half of the rows, counted like the duplicates.
#[tokio::test]
async fn sp011_half_of_the_rows_in_another_account_is_not_enough() {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    let second = new_account(&app.running, "Conta 2").await;
    import(&mut app, &first, &written(Statement::checking(), &MARCH)).await;
    let mut rows = MARCH[..3].to_vec();
    rows.extend([
        ("01-04-2026", "NOVA", -1),
        ("01-04-2026", "NOVA", -2),
        ("18-03-2026", "LOJA A", -1_000),
    ]);
    let half = written(Statement::checking(), &rows);
    // Told since SP-019, and still not stopped.
    let shown = preview(&mut app, &second, &half).await;
    assert_eq!(shown[FOUND]["row_count"], 3);
    assert_eq!(shown[FOUND]["confirmation_required"], false);
    rows.push(MARCH[4]);
    let more = written(Statement::checking(), &rows);
    let shown = preview(&mut app, &second, &more).await;
    assert_eq!(shown[FOUND]["row_count"], 4);
    assert_eq!(shown[FOUND]["file_row_count"], 7);
    assert_eq!(shown[FOUND]["confirmation_required"], true);
}
