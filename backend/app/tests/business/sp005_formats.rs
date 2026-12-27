//! SP-005: the header row, the separate columns of debit and credit and the
//! other CSV formats, through the API. S-002/AC-2, AC-3, AC-8 and SP-005/TC-3 to
//! TC-10. Invented files built by the test.

use axum::http::StatusCode;
use axum_test::multipart::MultipartForm;
use axum_test::TestResponse;
use bank_classifier::testing::workbooks::{Cell, Workbook as Book};
use serde_json::{json, Value};

#[cfg(unix)]
use crate::process::{data_folder, RunningProcess};
use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping, Importing, IMPORT, PREVIEW};
use crate::sp003_upload::ROUTES;
use crate::sp010_contract::import_address;
use crate::sp011_card::with_card;

const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

fn debit_credit(header_row: u32, date: &str, description: &str, columns: [&str; 2]) -> Value {
    json!({
        "header_row": header_row,
        "date_column": date,
        "description_column": description,
        "amount_mode": "debit_credit",
        "debit_column": columns[0],
        "credit_column": columns[1],
        "positive_is_spending": false
    })
}

/// Line, date and cents of what is stored.
fn stored(app: &Importing) -> Vec<(u32, String, i64)> {
    app.store()
        .prepare("SELECT row_number, movement_date, amount_cents FROM transactions ORDER BY 1, 2")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn cents(app: &Importing) -> Vec<i64> {
    stored(app).into_iter().map(|(_, _, cents)| cents).collect()
}

async fn with_header(app: &Importing, file: &str, header_row: &str) -> TestResponse {
    let form = app
        .form(file.into(), None)
        .add_text("header_row", header_row);
    app.running.post_form(PREVIEW, form).await
}

async fn assert_refused(app: &Importing, file: &str, chosen: Option<&Value>, code: &str) {
    for route in ROUTES {
        let refused = app.send(route, file.into(), chosen).await;
        assert_problem(&refused, UNPROCESSABLE, code);
    }
}

// S-002/AC-2
#[tokio::test]
async fn s002_ac2_the_header_is_proposed_below_the_title_and_another_can_be_chosen() {
    let app = Importing::start().await;
    let file = "Extrato de movimentos\nTitular;NOME INVENTADO\n\n\
                Dia;Texto;Quantia\n\
                Linha 1;x;y\n\
                05-03-2026;LOJA;-1,00\n06-03-2026;LOJA;-2,00\n";
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["header_row"], 5);
    let candidates = json!([
        { "row_number": 4, "cells": ["Dia", "Texto", "Quantia"] },
        { "row_number": 5, "cells": ["Linha •", "x", "y"] }
    ]);
    assert_eq!(preview["header_candidates"], candidates);
    assert!(!preview.to_string().contains("INVENTADO"));

    let chosen = body(&with_header(&app, file, "4").await);
    assert_eq!(chosen["header_row"], 4);
    assert_eq!(chosen["columns"], json!(["Dia", "Texto", "Quantia"]));
    assert_eq!(chosen["header_candidates"], candidates);
    assert_eq!(chosen["ignored_line_count"], 2);
    assert_eq!(chosen["sample_rows"].as_array().unwrap().len(), 3);
    assert!(chosen.get("proposed_mapping").is_none());
    // The title, a movement, no line, and one without content.
    for wrong in ["1", "2", "3", "6", "99"] {
        let refused = with_header(&app, file, wrong).await;
        assert_problem(&refused, UNPROCESSABLE, "mapping_invalid");
        assert!(!refused.text().contains("INVENTADO"));
    }

    let result = app
        .import(file.into(), &mapping(4, "Dia", "Texto", "Quantia"))
        .await;
    assert_eq!(result["import"]["added_count"], 2);
    assert_eq!(result["import"]["rejected_count"], 1);
    assert_eq!(result["mapping_used"]["header_row"], 4);
}

#[tokio::test]
async fn s002_ac2_the_names_of_the_chosen_header_are_proposed() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\nData;Descritivo;Valor\n05-03-2026;LOJA;-1,00\n";
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["header_row"], 1);
    let chosen = body(&with_header(&app, file, "2").await);
    let expected = mapping(2, "Data", "Descritivo", "Valor");
    assert_eq!(chosen["proposed_mapping"], expected);
    assert_eq!(chosen["readable_row_count"], 1);
    // Remembered, it is found again wherever it is, and a line chosen by the
    // person wins.
    app.import(file.into(), &expected).await;
    let remembered = app.preview(file.into(), None).await;
    assert_eq!(remembered["header_row"], 2);
    let other = body(&with_header(&app, file, "1").await);
    assert_eq!(other["header_row"], 1);
    assert_eq!(other["layout_changed"], true);
    let expected = mapping(1, "Data", "Descrição", "Montante");
    assert_eq!(other["proposed_mapping"], expected);
}

// S-002/AC-3
#[tokio::test]
async fn s002_ac3_a_debit_is_money_out_and_a_credit_is_money_in() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Débito;Crédito;Saldo\n\
                05-03-2026;LOJA;1.045,10;;100,00\n\
                06-03-2026;ORDENADO;;500;100,00\n\
                07-03-2026;SINAL;-2,00;0,00;100,00\n\
                08-03-2026;OS DOIS;1,00;2,00;100,00\n\
                09-03-2026;NENHUM;;;100,00\n";
    let proposed = debit_credit(1, "Data", "Descrição", ["Débito", "Crédito"]);
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["proposed_mapping"], proposed);
    assert_eq!(preview["sign_undecided"], false);
    assert_eq!(preview["readable_row_count"], 3);
    assert_eq!(preview["interpreted_rows"][0]["direction"], "out");
    assert_eq!(preview["interpreted_rows"][1]["direction"], "in");
    let result = app.import(file.into(), &proposed).await;
    assert_eq!(cents(&app), [-104_510, 50_000, -200]);
    let reasons: Vec<_> = result["rejected_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["row_number"].as_u64(), row["reason"].as_str()))
        .collect();
    let expected = [
        (Some(5), Some("debit_and_credit_both_filled")),
        (Some(6), Some("amount_unreadable")),
    ];
    assert_eq!(reasons, expected);
}

// S-002/AC-3, in a spreadsheet and in a card, whose sign is not asked.
#[tokio::test]
async fn s002_ac3_the_two_columns_of_a_spreadsheet_and_of_a_card() {
    let rows: [&[Cell]; 3] = [
        &["Data", "Descrição", "Valor a débito", "Valor a crédito"].map(Cell::Text),
        &[
            Cell::Date("46086"),
            Cell::Text("LOJA"),
            Cell::Number("45.1"),
        ],
        &[
            Cell::Date("46087"),
            Cell::Text("PAGAMENTO"),
            Cell::Missing,
            Cell::Number("20"),
        ],
    ];
    let app = with_card().await;
    let preview = app.preview(Book::of(&rows).bytes(), None).await;
    let columns = ["Valor a débito", "Valor a crédito"];
    let expected = debit_credit(1, "Data", "Descrição", columns);
    assert_eq!(preview["proposed_mapping"], expected);
    assert_eq!(preview["sign_undecided"], false);
    app.import(Book::of(&rows).bytes(), &expected).await;
    assert_eq!(cents(&app), [-4_510, 2_000]);
}

// SP-004, Behavior 9: the confirmation is for this form too.
#[tokio::test]
async fn sp005_a_file_with_two_columns_that_is_mostly_money_in_is_confirmed() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Débito;Crédito\n05-03-2026;ENTRADA;;1,00\n";
    let columns = debit_credit(1, "Data", "Descrição", ["Débito", "Crédito"]);
    let refused = app.send(IMPORT, file.into(), Some(&columns)).await;
    assert_problem(&refused, StatusCode::CONFLICT, "money_in_unconfirmed");
    app.import_confirmed(file.into(), &columns).await;
    assert_eq!(cents(&app), [100]);
}

// S-002/AC-8
#[tokio::test]
async fn s002_ac8_the_separator_the_date_and_the_decimals_are_those_of_the_file() {
    let expected = |row, date: &str, cents| (row, date.to_string(), cents);
    for file in [
        // Comma and decimal point; comma, and amounts with a comma in quotes;
        // tab and decimal comma; semicolon, a date with bars and thousands.
        "Data,Descrição,Montante\n2026-03-05,\"LOJA, SUL\",-1234.56\n2026-03-06,LOJA,7.5\n",
        "Data,Descrição,Montante\n2026-03-05,LOJA,\"-1234,56\"\n2026-03-06,LOJA,\"7,5\"\n",
        "Data\tDescrição\tMontante\r\n2026-03-05\tLOJA; SUL\t-1234,56\r\n06-03-2026\tX\t7,50\r\n",
        "Data;Descrição;Montante\n05/03/2026;LOJA, SUL;-1.234,56\n06/03/2026;X;7,50\n",
    ] {
        let app = Importing::start().await;
        let preview = app.preview(file.into(), None).await;
        assert_eq!(preview["file_kind"], "csv");
        let result = app.import_as_proposed(file.into()).await;
        assert_eq!(result["import"]["rejected_count"], 0, "{file}");
        let found = stored(&app);
        let all = [
            expected(2, "2026-03-05", -123_456),
            expected(3, "2026-03-06", 750),
        ];
        assert_eq!(found, all, "{file}");
    }
}

// S-002/AC-8: names nobody knows, the same reading in the preview and in the
// import.
#[tokio::test]
async fn s002_ac8_a_file_with_other_separators_and_unknown_names_is_mapped_by_hand() {
    for separator in [",", "\t"] {
        let app = Importing::start().await;
        let lines = [
            "Dia;Texto;Quantia",
            "2026-03-05;LOJA;-1.00",
            "2026-03-06;X;2.00",
        ];
        let file = lines.join("\n").replace(';', separator);
        let preview = app.preview(file.clone().into(), None).await;
        assert_eq!(preview["columns"], json!(["Dia", "Texto", "Quantia"]));
        assert_eq!(preview["header_row"], 1);
        let chosen = mapping(1, "Dia", "Texto", "Quantia");
        app.import(file.into(), &chosen).await;
        assert_eq!(cents(&app), [-100, 200]);
    }
}

// An amount with a comma that is not in quotes, in a file separated by commas:
// the row is seen, never read as whole euros.
#[tokio::test]
async fn s002_ac8_decimals_cut_by_the_separator_are_never_lost() {
    let app = Importing::start().await;
    let file = "Data,Descrição,Montante\n05-03-2026,LOJA,-12,34\n06-03-2026,LOJA,-5,99\n";
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["readable_row_count"], 0);
    for row in preview["interpreted_rows"].as_array().unwrap() {
        assert_eq!(row["reject_reason"], "amount_unreadable");
    }
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    let refused = app.send(IMPORT, file.into(), Some(&chosen)).await;
    assert_problem(&refused, UNPROCESSABLE, "no_readable_rows");
}

// SP-005/TC-3
#[tokio::test]
async fn sp005_tc3_a_row_whose_columns_moved_is_left_out_also_with_an_empty_end() {
    const HEADER: &str = "Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo";
    let good = "05-03-2026;05-03-2026;LOJA;-1.00;Débito;10.00";
    let moved = "05-03-2026;05-03-2026;LOJA;12;-5.00;Débito;";
    let app = Importing::start().await;
    let file = [HEADER, good, moved, good].join("\n");
    let result = app.import_as_proposed(file.into()).await;
    assert_eq!(cents(&app), [-100, -100]);
    assert_eq!(result["rejected_rows"][0]["row_number"], 3);
    assert_eq!(result["rejected_rows"][0]["reason"], "amount_unreadable");

    let app = Importing::start().await;
    let ended = [HEADER, &format!("{good};"), &format!("{good};")].join("\n");
    let result = app.import_as_proposed(ended.into()).await;
    assert_eq!(result["import"]["added_count"], 2);
    assert_eq!(result["import"]["rejected_count"], 0);
}

// SP-005/TC-4
#[tokio::test]
async fn sp005_tc4_a_file_without_a_header_is_refused_and_no_movement_is_lost() {
    let app = Importing::start().await;
    let rows = "05-03-2026;CAFE;-1,20\n06-03-2026;CAFE;-1,20\n07-03-2026;CAFE;-1,20\n";
    let by_position = mapping(1, "05-03-2026", "CAFE", "-1,20");
    for route in ROUTES {
        let refused = app.send(route, rows.into(), Some(&by_position)).await;
        assert_problem(&refused, UNPROCESSABLE, "header_missing");
        assert!(!refused.text().contains("CAFE"));
    }
    let refused = app.send(PREVIEW, rows.into(), None).await;
    assert_problem(&refused, UNPROCESSABLE, "header_missing");
    app.assert_nothing_stored();

    let file = format!("Quando;O quê;Quanto\n{rows}");
    let preview = app.preview(file.clone().into(), None).await;
    assert_eq!(preview["columns"], json!(["Quando", "O quê", "Quanto"]));
    let chosen = mapping(1, "Quando", "O quê", "Quanto");
    app.import(file.into(), &chosen).await;
    assert_eq!(cents(&app), [-120, -120, -120]);
}

/// Sends a file to the two routes of a real process, and says what it answered
/// and wrote.
#[cfg(unix)]
fn everything_told(files: &[(&str, Option<Value>)]) -> (Vec<(u16, String)>, String, Vec<u8>) {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    let mut answers = Vec::new();
    for (file, chosen) in files {
        let text = chosen.as_ref().map(Value::to_string).unwrap_or_default();
        for route in ROUTES {
            let parts = [
                ("account_id", account.as_bytes()),
                ("file", file.as_bytes()),
                ("mapping", text.as_bytes()),
            ];
            answers.push(process.post_statement(route, &parts));
        }
    }
    let output = process.stop("INT");
    let written = [output.stdout, output.stderr].concat();
    let store = std::fs::read(folder.path().join("bank-classifier.sqlite")).unwrap();
    (answers, String::from_utf8(written).unwrap(), store)
}

// SP-005/TC-5
#[cfg(unix)]
#[test]
fn sp005_tc5_a_line_with_an_account_number_is_never_shown_nor_logged() {
    let above = "EXTRATO;00000000077;EUR;;\nConta;0000MARCA;EUR;;\n";
    let header = "Dia;Nota;Texto;Quantia;Resto\n";
    let rows = "05-03-2026;x;LOJA;-1,00;9,00\n06-03-2026;x;LOJA;-2,00;8,00\n";
    let with = format!("{above}{header}{rows}");
    let without = format!("{above}{rows}");
    let chosen = mapping(3, "Dia", "Texto", "Quantia");
    let on_account_data = mapping(2, "Conta", "0000MARCA", "EUR");
    let (answers, written, _) = everything_told(&[
        (&with, Some(chosen)),
        (&with, Some(on_account_data)),
        (&without, None),
    ]);
    let code = |answer: &(u16, String)| -> Value {
        serde_json::from_str::<Value>(&answer.1).unwrap()["code"].clone()
    };
    let preview: Value = serde_json::from_str(&answers[0].1).unwrap();
    assert_eq!((answers[0].0, &preview["header_row"]), (200, &json!(3)));
    assert_eq!(answers[1].0, 201);
    assert_eq!(code(&answers[2]), "mapping_invalid");
    assert_eq!(code(&answers[3]), "mapping_invalid");
    assert_eq!(code(&answers[4]), "header_missing");
    for text in answers.iter().map(|answer| &answer.1).chain([&written]) {
        for secret in ["00000000077", "0000MARCA", "EXTRATO"] {
            assert!(!text.contains(secret), "{secret}");
        }
    }
}

// SP-005/TC-6
#[tokio::test]
async fn sp005_tc6_a_name_that_says_more_than_the_role_is_not_guessed() {
    let app = Importing::start().await;
    let file = "Data (valor);Data (lançamento);Descrição;Montante\n\
                09-03-2026;05-03-2026;LOJA;-1,00\n";
    let preview = app.preview(file.into(), None).await;
    let expected = mapping(1, "Data (lançamento)", "Descrição", "Montante");
    assert_eq!(preview["proposed_mapping"], expected);

    let file = "Data;Descrição;Montante (USD);Montante (EUR)\n05-03-2026;LOJA;-2,00;-1,00\n";
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["header_row"], 1);
    assert!(preview.get("proposed_mapping").is_none());
    assert!(preview.get("interpreted_rows").is_none());
}

// SP-005/TC-7
#[tokio::test]
async fn sp005_tc7_a_debit_or_a_credit_column_alone_is_refused() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Débito;Crédito\n05-03-2026;LOJA;1,00;\n06-03-2026;X;;2,00\n";
    for column in ["Débito", "Crédito"] {
        let alone = mapping(1, "Data", "Descrição", column);
        assert_refused(&app, file, Some(&alone), "debit_credit_columns").await;
    }
    app.assert_nothing_stored();

    // One that an earlier version remembered is not used either.
    app.store()
        .execute(
            "INSERT INTO column_mappings
             VALUES (?1, 1, 'Data', 'Descrição', 'signed', 'Débito', NULL, NULL, 0,
                 '2026-01-01T00:00:00Z')",
            [&app.account],
        )
        .unwrap();
    let preview = app.preview(file.into(), None).await;
    assert_eq!(preview["layout_changed"], true);
    assert_eq!(preview["proposed_mapping"]["amount_mode"], "debit_credit");
    let refused = app.send(IMPORT, file.into(), None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
}

#[tokio::test]
async fn sp005_the_columns_of_a_mapping_are_those_of_its_form() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Débito;Crédito\n05-03-2026;LOJA;1,00;\n";
    let good = debit_credit(1, "Data", "Descrição", ["Débito", "Crédito"]);
    let with = |key: &str, value: Value| {
        let mut changed = good.clone();
        changed[key] = value;
        changed
    };
    for wrong in [
        // SP-005/TC-9: the sign is not a choice here.
        with("positive_is_spending", json!(true)),
        with("credit_column", json!("Débito")),
        with("debit_column", json!("Data")),
        with("credit_column", json!("Descrição")),
        with("credit_column", json!("Outra")),
        with("credit_column", Value::Null),
        with("amount_column", json!("Débito")),
        with("amount_mode", json!("signed")),
    ] {
        assert_refused(&app, file, Some(&wrong), "mapping_invalid").await;
    }
    let mut without_sign = good.clone();
    without_sign
        .as_object_mut()
        .unwrap()
        .remove("positive_is_spending");
    app.import(file.into(), &without_sign).await;
    assert_eq!(cents(&app), [-100]);
}

// SP-005/TC-8 (API side)
#[tokio::test]
async fn sp005_tc8_a_file_without_a_date_that_can_be_read_has_no_readable_row() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\n5 mar 2026;LOJA;-1,00\n6 mar 2026;LOJA;-1,00\n";
    let preview = app.preview(file.into(), None).await;
    assert!(preview["proposed_mapping"].is_object());
    assert_eq!(preview["readable_row_count"], 0);
    for row in preview["interpreted_rows"].as_array().unwrap() {
        assert_eq!(row["reject_reason"], "date_unreadable");
    }
}

// SP-005/TC-9
#[tokio::test]
async fn sp005_tc9_two_columns_below_a_chosen_header_are_remembered() {
    let app = Importing::start().await;
    let march = "Débito;Crédito;Data;Descrição\na;b;c\nData;Descrição;Débito;Crédito\n\
                 05-03-2026;LOJA;1,00;\n";
    let chosen = body(&with_header(&app, march, "3").await);
    let expected = debit_credit(3, "Data", "Descrição", ["Débito", "Crédito"]);
    assert_eq!(chosen["proposed_mapping"], expected);
    let result = app.import(march.into(), &expected).await;
    assert!(result.get("mapping_not_remembered").is_none());

    let april = "Extrato\nData;Nota;Descrição;Crédito;Débito\n\
                 05-04-2026;x;ORDENADO;5,00;\n06-04-2026;x;LOJA;;2,00\n07-04-2026;x;LOJA;;3,00\n";
    let preview = app.preview(april.into(), None).await;
    assert_eq!(preview["layout_changed"], false);
    let on_line_2 = debit_credit(2, "Data", "Descrição", ["Débito", "Crédito"]);
    assert_eq!(preview["remembered_mapping"], on_line_2);
    let answer = app.send(IMPORT, april.into(), None).await;
    answer.assert_status(StatusCode::CREATED);
    assert_eq!(body(&answer)["mapping_used"], on_line_2);
    // In the order of the lines of the two files.
    assert_eq!(cents(&app), [500, -100, -200, -300]);

    let before = app.count("transactions");
    let without = "Data;Descrição;Débito;Outro\n05-05-2026;LOJA;1,00;x\n";
    let preview = app.preview(without.into(), None).await;
    assert_eq!(preview["layout_changed"], true);
    let refused = app.send(IMPORT, without.into(), None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
    assert_eq!(app.count("transactions"), before);

    // One form takes the place of the other, whole.
    let signed = "Data;Descrição;Montante\n05-06-2026;LOJA;-4,00\n";
    app.import_as_proposed(signed.into()).await;
    let preview = app.preview(signed.into(), None).await;
    let expected = mapping(1, "Data", "Descrição", "Montante");
    assert_eq!(preview["remembered_mapping"], expected);
}

// SP-005/TC-10
#[cfg(unix)]
#[test]
fn sp005_tc10_the_words_of_a_line_of_account_data_are_never_stored() {
    let file = "Titular;NOME INVENTADO;Euro\n05-03-2026;LOJA;-1,00\n";
    let chosen = mapping(1, "Titular", "NOME INVENTADO", "Euro");
    let (answers, written, store) = everything_told(&[(file, Some(chosen))]);
    assert_eq!(answers[1].0, 201);
    for (_, answer) in &answers {
        let answer: Value = serde_json::from_str(answer).unwrap();
        assert_eq!(answer["mapping_not_remembered"], "column_name_like_data");
    }
    let name = b"NOME INVENTADO";
    let holds = |content: &[u8]| content.windows(name.len()).any(|part| part == name);
    assert!(!holds(&store) && !holds(written.as_bytes()));
}

// SP-005/TC-10
#[tokio::test]
async fn sp005_tc10_one_known_name_is_enough_to_remember_the_columns() {
    let app = Importing::start().await;
    let known = "Data;Coisa;Quanto\n05-03-2026;LOJA;-1,00\n";
    let chosen = mapping(1, "Data", "Coisa", "Quanto");
    let result = app.import(known.into(), &chosen).await;
    assert!(result.get("mapping_not_remembered").is_none());
    let preview = app.preview(known.into(), None).await;
    assert_eq!(preview["remembered_mapping"], chosen);

    // What an earlier version remembered of a line like that is as none, and
    // goes with the next import.
    app.store()
        .execute_batch(
            "UPDATE column_mappings SET date_column = 'Titular',
                 description_column = 'NOME INVENTADO', amount_column = 'Euro'",
        )
        .unwrap();
    let other = "Titular;NOME INVENTADO;Euro\n06-03-2026;LOJA;-1,00\n";
    let preview = app.preview(other.into(), None).await;
    assert!(preview.get("remembered_mapping").is_none());
    assert_eq!(preview["layout_changed"], false);
    let accounts = body(&app.running.get("/api/accounts").await);
    assert_eq!(accounts[0]["has_mapping"], false);
    let columns = mapping(1, "Titular", "NOME INVENTADO", "Euro");
    let result = app.import(other.into(), &columns).await;
    assert_eq!(app.count("column_mappings"), 0);
    let address = import_address(result["import"]["id"].as_str().unwrap());
    app.running.delete(&address).await.assert_status_ok();
}

// The choice of a header is only for the preview; its form is checked first.
#[tokio::test]
async fn sp005_a_header_row_is_a_line_number() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\n05-03-2026;LOJA;-1,00\n";
    for wrong in ["0", "-1", "x", "1.5"] {
        let refused = with_header(&app, file, wrong).await;
        assert_problem(&refused, UNPROCESSABLE, "validation_failed");
    }
    // A mapping has a line of its own.
    let both = app
        .form(
            file.into(),
            Some(&mapping(1, "Data", "Descrição", "Montante")),
        )
        .add_text("header_row", "1");
    let refused = app.running.post_form(PREVIEW, both).await;
    assert_problem(&refused, UNPROCESSABLE, "mapping_invalid");
    let empty: MultipartForm = app.form(file.into(), None);
    app.running
        .post_form(PREVIEW, empty)
        .await
        .assert_status_ok();
}

/// The preview tells what the import then leaves out.
async fn assert_told_before(app: &Importing, file: Vec<u8>, chosen: &Value) -> usize {
    let preview = app.preview(file.clone(), Some(chosen)).await;
    let result = app.import_confirmed(file, chosen).await;
    let left_out = result["rejected_rows"].as_array().unwrap();
    assert_eq!(preview["rejected_row_count"], left_out.len());
    assert_eq!(
        preview["rejected_row_count"],
        result["import"]["rejected_count"]
    );
    let told = preview["rejected_rows"].as_array().unwrap();
    assert_eq!(told[..], left_out[..left_out.len().min(100)]);
    assert_eq!(told.len(), left_out.len().min(100));
    left_out.len()
}

// QA of cycle 10, finding 4
#[tokio::test]
async fn qa4_the_preview_tells_the_rows_that_the_import_leaves_out() {
    let header = "Data;Descrição;Montante;Nota\n";
    let odd = "ontem;LOJA;-1,00;a\n05-03-2026;LOJA;x;b\n05-03-2026;;-1,00;c\n\
               05-03-2026;LOJA; SUL;-1,00;d\n05-03-2026;LOJA;-2,00\n";
    let good = "05-03-2026;LOJA;-1,00;x\n";
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    for (rows, expected) in [
        (good.to_string(), 0),
        (odd.to_string(), 4),
        // Beyond the first rows shown, and more than are told.
        (format!("{}{odd}", good.repeat(30)), 4),
        (format!("{good}{}", odd.repeat(26)), 104),
    ] {
        let app = Importing::start().await;
        let file = format!("{header}{rows}");
        let count = assert_told_before(&app, file.into(), &chosen).await;
        assert_eq!(count, expected);
    }

    let separate = "Data;Descrição;Débito;Crédito\n05-03-2026;A;1,00;2,00\n\
                    05-03-2026;B;;\n05-03-2026;C;1,00;\n05-03-2026;D;;-1,00\n";
    let columns = debit_credit(1, "Data", "Descrição", ["Débito", "Crédito"]);
    let app = Importing::start().await;
    let count = assert_told_before(&app, separate.into(), &columns).await;
    assert_eq!(count, 3);

    let rows: [&[Cell]; 4] = [
        &["Data", "Descrição", "Montante"].map(Cell::Text),
        &[Cell::Date("46086"), Cell::Text("A"), Cell::Number("-1.234")],
        &[Cell::Number("46086"), Cell::Text("B"), Cell::Number("-1")],
        &[Cell::Date("46086"), Cell::Text("C"), Cell::Number("-1")],
    ];
    let app = Importing::start().await;
    let count = assert_told_before(&app, Book::of(&rows).bytes(), &chosen).await;
    assert_eq!(count, 2);

    // No mapping applies: nothing is told of rows that nobody has read.
    let unknown = "Dia;Texto;Quantia\n05-03-2026;LOJA;-1,00\n";
    let preview = app.preview(unknown.into(), None).await;
    assert!(preview.get("rejected_row_count").is_none());
    assert!(preview.get("rejected_rows").is_none());
}

#[cfg(unix)]
#[test]
fn qa4_the_rows_left_out_are_not_logged() {
    let file = "Data;Descrição;Montante\nMARCADOR;SEGREDO;-1,00\n05-03-2026;LOJA;-1,00\n";
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    let (answers, written, store) = everything_told(&[(file, Some(chosen))]);
    assert!(answers.iter().all(|(_, answer)| answer.contains("SEGREDO")));
    for marker in ["MARCADOR", "SEGREDO"] {
        assert!(!written.contains(marker), "{marker}");
        let is_there = store
            .windows(marker.len())
            .any(|part| part == marker.as_bytes());
        assert!(!is_there, "{marker}");
    }
}

// QA of cycle 10, finding 6
#[tokio::test]
async fn qa6_one_amount_with_commas_for_the_thousands_does_not_spoil_the_column() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\n05-03-2026;RENDA;-1,234.56\n\
                06-03-2026;LOJA;-2.00\n07-03-2026;LOJA;-3.50\n";
    let result = app.import_as_proposed(file.into()).await;
    assert_eq!(result["import"]["rejected_count"], 0);
    assert_eq!(cents(&app), [-123_456, -200, -350]);

    let doubtful = "Data;Descrição;Montante\n05-03-2026;RENDA;-1,234\n06-03-2026;LOJA;-2.00\n";
    let preview = app.preview(doubtful.into(), None).await;
    assert_eq!(preview["readable_row_count"], 0);
}

/// The cents of each row with these columns; nothing for a row left out, which
/// must be told as an amount that cannot be read.
async fn read_amounts(file: &str, chosen: &Value) -> Vec<Option<i64>> {
    let app = Importing::start().await;
    let preview = app.preview(file.into(), Some(chosen)).await;
    let rows = preview["interpreted_rows"].as_array().unwrap();
    rows.iter()
        .map(|row| {
            let cents = row["amount_cents"].as_i64();
            assert!(cents.is_some() || row["reject_reason"] == "amount_unreadable");
            cents
        })
        .collect()
}

// Review of cycle 10, suggestion 3: the cents fell in the next column.
#[tokio::test]
async fn cut_a_decimal_comma_that_is_also_the_separator_never_loses_the_cents() {
    let signed = mapping(1, "Data", "Descrição", "Montante");
    let separate = debit_credit(1, "Data", "Descrição", ["Débito", "Crédito"]);
    for (header, rows, chosen) in [
        ("Montante,Nota", &["-1,20", "-15,5", "-3,00"][..], &signed),
        ("Montante,Nota", &["1,20"], &signed),
        ("Montante", &["-1,20", "-15,50"], &signed),
        ("Montante", &["-1,20"], &signed),
        ("Montante,Nota,Outra", &["-1,20", "-1,20,x"], &signed),
        ("Montante,Nota", &["-1,20,", "-15,50,"], &signed),
        ("Débito,Crédito,Nota", &["1,20", ",1,20", "0,50"], &separate),
        ("Débito,Crédito", &["1,20", ",1,20", "0,50,"], &separate),
    ] {
        let rows: Vec<_> = rows
            .iter()
            .map(|row| format!("05-03-2026,CAFE,{row}\n"))
            .collect();
        let file = format!("Data,Descrição,{header}\n{}", rows.concat());
        let amounts = read_amounts(&file, chosen).await;
        assert!(amounts.iter().all(Option::is_none), "{file}{amounts:?}");
        let app = Importing::start().await;
        let refused = app.send(IMPORT, file.into(), Some(chosen)).await;
        assert_problem(&refused, UNPROCESSABLE, "no_readable_rows");
    }
}

// The cases of QA, in both answers.
#[tokio::test]
async fn cut_only_the_rows_in_doubt_are_left_out() {
    let point = "05-03-2026,A,-1.20,\n05-03-2026,B,-1.20,20\n";
    let quoted = "05-03-2026,A,\"-1,20\",\n05-03-2026,B,\"-1,20\",20\n";
    for (header, good, bad) in [
        ("Montante,", point, "-1,20"),
        ("Montante,Saldo", point, "-1,20"),
        ("Montante,Loja", quoted, "-1,20"),
        ("Montante,", quoted, "-1,20"),
        ("Montante,Saldo", point, "-1,234.56"),
    ] {
        let app = Importing::start().await;
        let file = format!("Data,Descrição,{header}\n{good}05-03-2026,CAFE,{bad}\n");
        let chosen = mapping(1, "Data", "Descrição", "Montante");
        let count = assert_told_before(&app, file.into(), &chosen).await;
        assert_eq!(count, 1, "{header} {bad}");
        assert_eq!(cents(&app), [-120, -120]);
    }
}
