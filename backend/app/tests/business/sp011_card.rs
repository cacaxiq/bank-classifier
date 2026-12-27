//! S-005/AC-2 (API side), SP-011/TC-2 and TC-3: the sign of a card file is
//! proposed from the whole file, shown, chosen by the person and remembered.
//! Invented files built by the test.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{mapping, Importing, IMPORT};
use crate::sp003_upload::{new_account, new_account_of};

/// The application with one credit card account.
pub async fn with_card() -> Importing {
    let mut app = Importing::start().await;
    app.account = new_account_of(&app.running, "Cartão", "credit_card").await;
    app
}

/// The columns of the card export, with a choice of sign.
fn card_mapping(positive_is_spending: bool) -> Value {
    let mut chosen = mapping(11, "Data de lançamento", "Descrição", "Montante");
    chosen["positive_is_spending"] = json!(positive_is_spending);
    chosen
}

fn card_file(amounts: &[i64]) -> Vec<u8> {
    amounts
        .iter()
        .fold(Statement::card(), |file, cents| {
            file.movement("05-03-2026", "LOJA INVENTADA", *cents)
        })
        .exported()
}

/// Line number, cents and direction of the rows shown.
fn shown(preview: &Value) -> Vec<(u64, i64, String)> {
    let rows = preview["interpreted_rows"].as_array().unwrap();
    assert_eq!(rows.len(), preview["sample_rows"].as_array().unwrap().len());
    rows.iter()
        .map(|row| {
            (
                row["row_number"].as_u64().unwrap(),
                row["amount_cents"].as_i64().unwrap(),
                row["direction"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn row(number: u64, cents: i64, direction: &str) -> (u64, i64, String) {
    (number, cents, direction.to_string())
}

// S-005/AC-2
#[tokio::test]
async fn s005_ac2_the_sign_is_proposed_shown_changed_and_remembered() {
    let app = with_card().await;
    let file = card_file(&[4_510, 1_000, -30_000, 1_000, 1_000]);
    let preview = app.preview(file.clone(), None).await;
    assert_eq!(preview["proposed_mapping"], card_mapping(true));
    assert_eq!(preview["mostly_money_in"], false);
    // The text stays as the file has it; what is read changes sign.
    assert_eq!(preview["sample_rows"][0][4], "45.10");
    let as_spending = [
        row(12, -4_510, "out"),
        row(13, -1_000, "out"),
        row(14, 30_000, "in"),
        row(15, -1_000, "out"),
        row(16, -1_000, "out"),
    ];
    assert_eq!(shown(&preview), as_spending);

    let changed = app.preview(file.clone(), Some(&card_mapping(false))).await;
    let as_written = [
        row(12, 4_510, "in"),
        row(13, 1_000, "in"),
        row(14, -30_000, "out"),
        row(15, 1_000, "in"),
        row(16, 1_000, "in"),
    ];
    assert_eq!(shown(&changed), as_written);
    assert_eq!(changed["mostly_money_in"], true);
    app.assert_nothing_stored();

    let result = app.import(file, &card_mapping(true)).await;
    assert_eq!(result["mapping_used"], card_mapping(true));
    let stored: Vec<i64> = app
        .store()
        .prepare("SELECT amount_cents FROM transactions ORDER BY row_number")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(stored, [-4_510, -1_000, 30_000, -1_000, -1_000]);

    // Remembered: a file with other signs is read the same way.
    let refunds = card_file(&[-700, -800, 900]);
    let preview = app.preview(refunds.clone(), None).await;
    assert_eq!(preview["remembered_mapping"], card_mapping(true));
    assert!(preview.get("proposed_mapping").is_none());
    assert_eq!(shown(&preview)[0], row(12, 700, "in"));
    assert_eq!(preview["mostly_money_in"], true);
    let refused = app.send(IMPORT, refunds, None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "money_in_unconfirmed");
}

// S-005/AC-2: the other choice is remembered too, against the proposal.
#[tokio::test]
async fn s005_ac2_a_choice_against_the_proposal_is_kept() {
    let app = with_card().await;
    app.import_confirmed(card_file(&[100, 200]), &card_mapping(false))
        .await;
    let preview = app.preview(card_file(&[300, 400]), None).await;
    assert_eq!(preview["remembered_mapping"], card_mapping(false));
    assert_eq!(shown(&preview)[0], row(12, 300, "in"));
}

// SP-011/TC-2
#[tokio::test]
async fn sp011_tc2_the_sign_is_proposed_from_a_clear_majority_and_only_for_a_card() {
    let mut app = with_card().await;
    let card = app.account.clone();
    let checking = new_account(&app.running, "Outra conta").await;
    // The first 10 rows, which are shown, say the contrary of the file.
    let mut late = vec![-100; 10];
    late.extend([100; 11]);
    for (amounts, proposed) in [
        (&[100, 200, 300, 400, -300][..], json!(true)),
        (&[-100, -200, -300, -400, 300], json!(false)),
        (&[0, 100, 100, 100, 100, 100], json!(true)),
        // A tie, few rows, and nothing to tell by.
        (&[100, -100, 100, -100, 100, -100], Value::Null),
        (&[100, 200, -300], Value::Null),
        (&[100], Value::Null),
        (&[0, 0], Value::Null),
        (&late, Value::Null),
    ] {
        for (account, expected) in [(&card, proposed), (&checking, json!(false))] {
            app.account = account.clone();
            let preview = app.preview(card_file(amounts), None).await;
            let sign = &preview["proposed_mapping"]["positive_is_spending"];
            assert_eq!(*sign, expected, "{amounts:?}");
            assert_eq!(preview["sign_undecided"], expected.is_null());
            if !expected.is_null() {
                let inverted = expected == true;
                let read = shown(&preview)[0].1;
                assert_eq!(read, if inverted { -amounts[0] } else { amounts[0] });
            }
        }
    }
    // The whole file, not the rows shown.
    app.account = card;
    let mut late = vec![-100; 10];
    late.extend([100; 30]);
    let preview = app.preview(card_file(&late), None).await;
    assert_eq!(preview["proposed_mapping"]["positive_is_spending"], true);
}

// QA of cycle 07, finding 2: one purchase and the payment.
#[tokio::test]
async fn sp011_a_file_that_does_not_tell_the_sign_waits_for_the_person() {
    let app = with_card().await;
    let file = card_file(&[1_200, -4_510]);
    let preview = app.preview(file.clone(), None).await;
    let mut without_sign = card_mapping(true);
    let members = without_sign.as_object_mut().unwrap();
    members.remove("positive_is_spending");
    assert_eq!(preview["sign_undecided"], true);
    assert_eq!(preview["proposed_mapping"], without_sign);
    assert!(preview.get("interpreted_rows").is_none());
    assert!(preview.get("mostly_money_in").is_none());
    assert_eq!(preview["sample_rows"].as_array().unwrap().len(), 2);

    let refused = app.send(IMPORT, file.clone(), Some(&without_sign)).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "sign_required");
    app.assert_nothing_stored();
    assert_eq!(app.count("column_mappings"), 0);

    let decided = app.preview(file.clone(), Some(&card_mapping(true))).await;
    assert_eq!(decided["sign_undecided"], false);
    assert_eq!(shown(&decided)[0], row(12, -1_200, "out"));
    app.import(file.clone(), &card_mapping(true)).await;
    // Remembered, so a short file is not asked again.
    let next = app.preview(file, None).await;
    assert_eq!(next["sign_undecided"], false);
    assert_eq!(next["remembered_mapping"], card_mapping(true));
}

// Columns chosen by hand: the file is asked for the sign too.
#[tokio::test]
async fn sp011_a_mapping_sent_without_a_sign_is_completed_when_the_file_tells_it() {
    let mut app = with_card().await;
    let columns = |sign: Option<bool>| {
        let mut chosen = mapping(1, "Dia", "Texto", "Quantia");
        match sign {
            Some(sign) => chosen["positive_is_spending"] = json!(sign),
            None => drop(
                chosen
                    .as_object_mut()
                    .unwrap()
                    .remove("positive_is_spending"),
            ),
        }
        chosen
    };
    let file = |rows| {
        format!(
            "Dia;Texto;Quantia\n{}",
            "05-03-2026;LOJA;1,00\n".repeat(rows)
        )
    };
    let preview = app.preview(file(6).into(), Some(&columns(None))).await;
    assert_eq!(preview["proposed_mapping"], columns(Some(true)));
    assert_eq!(shown(&preview)[0], row(2, -100, "out"));
    let preview = app.preview(file(2).into(), Some(&columns(None))).await;
    assert_eq!(preview["proposed_mapping"], columns(None));
    assert_eq!(preview["sign_undecided"], true);

    app.account = new_account(&app.running, "Outra conta").await;
    let preview = app.preview(file(2).into(), Some(&columns(None))).await;
    assert_eq!(preview["proposed_mapping"], columns(Some(false)));
    // To import, somebody has to say it.
    let sent = columns(None);
    let refused = app.send(IMPORT, file(2).into(), Some(&sent)).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "sign_required");
}

// Behavior 2a: a changed layout brings a proposal, with its sign.
#[tokio::test]
async fn sp011_a_changed_layout_of_a_card_brings_a_new_proposal_of_the_sign() {
    let app = with_card().await;
    app.import_confirmed(card_file(&[100]), &card_mapping(false))
        .await;
    let rows = "05-03-2026;LOJA;1,00\n".repeat(5);
    let changed = format!("Data;Descrição;Valor\n{rows}");
    let preview = app.preview(changed.into(), None).await;
    assert_eq!(preview["layout_changed"], true);
    assert_eq!(preview["remembered_mapping"], card_mapping(false));
    assert_eq!(preview["proposed_mapping"]["positive_is_spending"], true);
    assert_eq!(shown(&preview)[0], row(2, -100, "out"));

    // Review of cycle 07: a file that does not tell assumes neither the
    // remembered sign nor the contrary.
    let changed = "Data;Descrição;Valor\n05-03-2026;LOJA;12,00\n05-03-2026;PAGO;-45,10\n";
    let preview = app.preview(changed.into(), None).await;
    assert_eq!(preview["layout_changed"], true);
    assert_eq!(preview["remembered_mapping"], card_mapping(false));
    assert_eq!(preview["sign_undecided"], true);
}

// Behavior 2a: a row of each sign is shown when the file has both.
#[tokio::test]
async fn sp011_the_first_row_of_a_missing_sign_is_shown_after_the_first_ten() {
    let app = with_card().await;
    let purchases = |count| vec![100; count];
    let with = |mut amounts: Vec<i64>, more: &[i64]| {
        amounts.extend(more);
        amounts
    };
    for (amounts, extra) in [
        (with(purchases(12), &[-300, -400]), &[(24, 300, "in")][..]),
        (with(purchases(9), &[-300, 200, -400]), &[]),
        (purchases(12), &[]),
        // A zero is on neither side.
        (
            with(vec![0; 10], &[0, 100, 100, 100, 100, 100, -300]),
            &[(23, -100, "out"), (28, 300, "in")],
        ),
        (
            with(vec![0; 10], &[-300, 100, 100, 100, 100, 100]),
            &[(22, 300, "in"), (23, -100, "out")],
        ),
    ] {
        let preview = app.preview(card_file(&amounts), None).await;
        let rows = shown(&preview);
        let extra: Vec<_> = extra
            .iter()
            .map(|(number, cents, direction)| row(*number, *cents, direction))
            .collect();
        assert_eq!(rows[10..], extra, "{amounts:?}");
        assert_eq!(rows[9].0, 21);
    }

    // While the sign is undecided, a row of each side helps to choose it.
    let undecided = with(vec![0; 10], &[100, 100, -300]);
    let preview = app.preview(card_file(&undecided), None).await;
    let rows = preview["sample_rows"].as_array().unwrap();
    assert_eq!(rows.len(), 12);
    assert_eq!([&rows[10][4], &rows[11][4]], ["1.00", "-3.00"]);

    // A row that cannot be read shows no sign, and is not the one added.
    let first = (0..10).fold(Statement::card(), |file, _| {
        file.movement("05-03-2026", "LOJA", 100)
    });
    let file = first
        .line("ontem;ontem;LOJA;-;-5.00")
        .movement("05-03-2026", "PAGAMENTO", -700)
        .exported();
    let preview = app.preview(file.clone(), None).await;
    assert_eq!(shown(&preview)[10..], [row(23, 700, "in")]);

    // Without a mapping nobody knows a sign: the first 10.
    let unknown = format!("Dia;Texto;Quantia\n{}", "05-03-2026;LOJA;1,00\n".repeat(12));
    let preview = app.preview(unknown.into(), None).await;
    assert_eq!(preview["sample_rows"].as_array().unwrap().len(), 10);
}

// SP-011/TC-3
#[tokio::test]
async fn sp011_tc3_the_confirmation_is_judged_after_the_choice_of_sign() {
    let mut app = with_card().await;
    let card = app.account.clone();
    let checking = new_account(&app.running, "Outra conta").await;
    let file = card_file(&[1_000, 2_000, -3_000, 500, 400]);
    for (account, chosen) in [
        (&card, card_mapping(false)),
        (&checking, card_mapping(false)),
    ] {
        app.account = account.clone();
        let refused = app.send(IMPORT, file.clone(), Some(&chosen)).await;
        assert_problem(&refused, StatusCode::CONFLICT, "money_in_unconfirmed");
    }
    // What is proposed for the checking account asks too.
    let preview = app.preview(file.clone(), None).await;
    assert_eq!(preview["proposed_mapping"], card_mapping(false));
    assert_eq!(preview["mostly_money_in"], true);
    app.assert_nothing_stored();
    assert_eq!(app.count("column_mappings"), 0);

    app.account = card;
    let result = app.import_as_proposed(file).await;
    assert_eq!(result["import"]["added_count"], 5);
}
