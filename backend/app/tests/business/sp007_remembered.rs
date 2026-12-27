//! S-002/AC-4 and AC-5 (API side), SP-007/TC-1 and TC-2: an account remembers
//! how its files are read, and a file whose layout changed is noticed.
//! Invented files built by the test.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping, Importing, IMPORT, PREVIEW};
use crate::sp003_upload::new_account;

/// A file with one column name that is known, so that its columns are
/// remembered (SP-005, Behavior 5b), and two that are not, so that nothing can be
/// proposed.
fn unknown_names(rows: &str) -> Vec<u8> {
    format!("Data;Texto;Quantia\n{rows}").into()
}

fn unknown_mapping() -> Value {
    mapping(1, "Data", "Texto", "Quantia")
}

/// Whether the account is told to have a mapping.
async fn has_mapping(app: &Importing) -> bool {
    let accounts = body(&app.running.get("/api/accounts").await);
    let mut accounts = accounts.as_array().unwrap().iter();
    let own = accounts.find(|one| one["id"] == app.account.as_str());
    own.unwrap()["has_mapping"].as_bool().unwrap()
}

async fn remembered(app: &Importing, file: Vec<u8>) -> Value {
    app.preview(file, None).await["remembered_mapping"].clone()
}

/// Imports without sending a mapping.
async fn import_as_remembered(app: &Importing, file: Vec<u8>) -> Value {
    let answer = app.send(IMPORT, file, None).await;
    answer.assert_status(StatusCode::CREATED);
    body(&answer)
}

// S-002/AC-4
#[tokio::test]
async fn s002_ac4_the_next_file_is_read_with_the_remembered_mapping() {
    let app = Importing::start().await;
    assert!(!has_mapping(&app).await);
    let first = unknown_names("05-03-2026;LOJA A;-1,00\n04-03-2026;LOJA B;-2,00\n");
    app.import(first, &unknown_mapping()).await;
    assert!(has_mapping(&app).await);

    let second = unknown_names("06-04-2026;LOJA C;-3,00\n05-03-2026;LOJA A;-1,00\n");
    let preview = app.preview(second.clone(), None).await;
    assert_eq!(
        preview,
        json!({
            "file_kind": "csv",
            "header_row": 1,
            "columns": ["Data", "Texto", "Quantia"],
            "sample_rows": [["06-04-2026", "LOJA C", "-3,00"], ["05-03-2026", "LOJA A", "-1,00"]],
            "ignored_line_count": 0,
            "layout_changed": false,
            "sign_undecided": false,
            "remembered_mapping": unknown_mapping(),
            "interpreted_rows": [
                { "row_number": 2, "movement_date": "2026-04-06", "description": "LOJA C",
                  "amount_cents": -300, "direction": "out" },
                { "row_number": 3, "movement_date": "2026-03-05", "description": "LOJA A",
                  "amount_cents": -100, "direction": "out" }
            ],
            "mostly_money_in": false,
            "readable_row_count": 2,
            "rejected_row_count": 0,
            "rejected_rows": [],
            "header_candidates": [
                { "row_number": 1, "cells": ["Data", "Texto", "Quantia"] }
            ]
        })
    );

    let result = import_as_remembered(&app, second).await;
    assert_eq!(result["mapping_used"], unknown_mapping());
    // Behavior 4: what the account holds is skipped here too.
    assert_eq!(result["import"]["added_count"], 1);
    assert_eq!(result["import"]["skipped_count"], 1);
    assert_eq!(app.count("transactions"), 3);
    assert_eq!(app.count("column_mappings"), 1);
}

// Behavior 2: names that are known are not proposed again.
#[tokio::test]
async fn sp007_the_choice_of_the_person_wins_over_the_known_names() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .line("05-03-2026;06-03-2026;LOJA;-1.00;Débito;10.00")
        .exported();
    let by_value_date = mapping(13, "Data valor", "Descrição", "Montante");
    app.import(file.clone(), &by_value_date).await;

    let preview = app.preview(file.clone(), None).await;
    assert_eq!(preview["remembered_mapping"], by_value_date);
    assert!(preview.get("proposed_mapping").is_none());
    let read = &preview["interpreted_rows"][0]["movement_date"];
    assert_eq!(read, "2026-03-06");

    // Behavior 5a: another one sent is used, and the remembered one still told.
    let other = mapping(13, "Data lançamento", "Descrição", "Montante");
    let preview = app.preview(file.clone(), Some(&other)).await;
    assert_eq!(preview["remembered_mapping"], by_value_date);
    let read = &preview["interpreted_rows"][0]["movement_date"];
    assert_eq!(read, "2026-03-05");
    assert_eq!(remembered(&app, file.clone()).await, by_value_date);

    // Imported, it replaces the remembered one.
    app.import(file.clone(), &other).await;
    assert_eq!(remembered(&app, file).await, other);
    assert_eq!(app.count("column_mappings"), 1);
}

// S-002/AC-5
#[tokio::test]
async fn s002_ac5_a_changed_layout_is_told_and_mapped_again() {
    let app = Importing::start().await;
    let before = unknown_names("05-03-2026;LOJA;-1,00\n");
    app.import(before.clone(), &unknown_mapping()).await;

    let changed = Statement::checking()
        .movement("05-04-2026", "LOJA NOVA", -200)
        .exported();
    let proposed = mapping(13, "Data lançamento", "Descrição", "Montante");
    let preview = app.preview(changed.clone(), None).await;
    assert_eq!(preview["layout_changed"], true);
    assert_eq!(preview["remembered_mapping"], unknown_mapping());
    assert_eq!(preview["proposed_mapping"], proposed);
    assert_eq!(preview["columns"].as_array().unwrap().len(), 6);
    assert_eq!(preview["sample_rows"].as_array().unwrap().len(), 1);
    assert_eq!(preview["interpreted_rows"][0]["amount_cents"], -200);

    let refused = app.send(IMPORT, changed.clone(), None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
    assert_eq!(app.count("imports"), 1);
    assert_eq!(app.count("transactions"), 1);
    assert_eq!(remembered(&app, before.clone()).await, unknown_mapping());

    app.import(changed.clone(), &proposed).await;
    let preview = app.preview(changed.clone(), None).await;
    assert_eq!(preview["layout_changed"], false);
    assert_eq!(preview["remembered_mapping"], proposed);
    import_as_remembered(&app, changed).await;
    // The old one is gone.
    let refused = app.send(IMPORT, before, None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
}

// S-002/AC-5: one mapped column is enough, and so is another way to write it.
#[tokio::test]
async fn s002_ac5_every_mapped_column_must_be_there_with_the_same_text() {
    let app = Importing::start().await;
    let row = "05-03-2026;LOJA;-1,00;x\n";
    let file = |header: &str| format!("{header}\n{row}").into_bytes();
    app.import(file("Data;Texto;Quantia;Nota"), &unknown_mapping())
        .await;
    for header in [
        "Datas;Texto;Quantia;Nota",
        "Data;Descritivo;Quantia;Nota",
        "Data;Texto;Valor;Nota",
        "data;Texto;Quantia;Nota",
    ] {
        let preview = app.preview(file(header), None).await;
        assert_eq!(preview["layout_changed"], true, "{header}");
        // Nothing is known of these names: she chooses again.
        assert!(preview.get("proposed_mapping").is_none());
        assert!(preview.get("interpreted_rows").is_none());
        assert!(preview.get("mostly_money_in").is_none());
        let refused = app.send(IMPORT, file(header), None).await;
        assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
    }
    // Other columns may come, go and change place.
    for file in [
        file(" Data ;Texto; Quantia;Outra"),
        "Quantia;Nova;Texto;Data\n-1,00;x;LOJA;05-03-2026\n".into(),
    ] {
        let preview = app.preview(file.clone(), None).await;
        assert_eq!(preview["layout_changed"], false);
        let result = import_as_remembered(&app, file).await;
        assert_eq!(result["import"]["skipped_count"], 1);
    }
}

// SP-007/TC-1
#[tokio::test]
async fn sp007_tc1_each_account_keeps_its_own_mapping() {
    let mut app = Importing::start().await;
    let file = Statement::checking()
        .line("05-03-2026;06-03-2026;LOJA;-1.00;Débito;10.00")
        .exported();
    let by_booking = mapping(13, "Data lançamento", "Descrição", "Montante");
    let by_value_date = mapping(13, "Data valor", "Descrição", "Montante");
    let first = app.account.clone();
    app.import(file.clone(), &by_booking).await;

    let second = new_account(&app.running, "Outra conta").await;
    app.account = second.clone();
    let preview = app.preview(file.clone(), None).await;
    assert!(preview.get("remembered_mapping").is_none());
    assert_eq!(preview["layout_changed"], false);
    assert!(!has_mapping(&app).await);
    let refused = app.send(IMPORT, file.clone(), None).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "mapping_required");
    app.import(file.clone(), &by_value_date).await;

    for (account, own) in [(first, by_booking), (second, by_value_date)] {
        app.account = account;
        assert_eq!(remembered(&app, file.clone()).await, own);
        let result = import_as_remembered(&app, file.clone()).await;
        assert_eq!(result["mapping_used"], own);
        assert_eq!(result["import"]["added_count"], 0);
    }
}

// SP-007/TC-2
#[tokio::test]
async fn sp007_tc2_the_header_is_found_by_its_names_on_another_line() {
    let app = Importing::start().await;
    let march = Statement::checking().movement("05-03-2026", "LOJA A", -100);
    app.import_as_proposed(march.exported()).await;

    let april = Statement::checking().movement("05-04-2026", "LOJA B", -200);
    let text = april.text();
    let two_lines_less = text.splitn(3, "\r\n").nth(2).unwrap();
    let on_line_11 = mapping(11, "Data lançamento", "Descrição", "Montante");
    let preview = app.preview(two_lines_less.into(), None).await;
    assert_eq!(preview["layout_changed"], false);
    assert_eq!(preview["header_row"], 11);
    assert_eq!(preview["remembered_mapping"], on_line_11);
    assert_eq!(preview["interpreted_rows"][0]["row_number"], 12);

    let result = import_as_remembered(&app, two_lines_less.into()).await;
    assert_eq!(result["mapping_used"], on_line_11);
    assert_eq!(result["import"]["added_count"], 1);
    // Only a mapping that is sent is remembered.
    let line: u32 = app
        .store()
        .query_row("SELECT header_row FROM column_mappings", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(line, 13);
}

// Behavior 4: the confirmation of SP-004, Behavior 9.
#[tokio::test]
async fn sp007_a_file_that_is_mostly_money_in_is_confirmed_with_a_remembered_mapping_too() {
    let app = Importing::start().await;
    let out = unknown_names("05-03-2026;LOJA;-1,00\n");
    app.import(out, &unknown_mapping()).await;
    let money_in = unknown_names("06-03-2026;ENTRADA;5,00\n");
    let preview = app.preview(money_in.clone(), None).await;
    assert_eq!(preview["mostly_money_in"], true);
    let refused = app.send(IMPORT, money_in.clone(), None).await;
    assert_problem(&refused, StatusCode::CONFLICT, "money_in_unconfirmed");
    assert_eq!(app.count("transactions"), 1);

    let confirmed = app
        .form(money_in, None)
        .add_text("money_in_confirmed", "true");
    let answer = app.running.post_form(IMPORT, confirmed).await;
    answer.assert_status(StatusCode::CREATED);
    assert_eq!(app.count("transactions"), 2);
}

// Behavior 1: an import that fails stores no mapping, and keeps the one there.
#[tokio::test]
async fn sp007_an_import_that_fails_changes_no_mapping() {
    let app = Importing::start().await;
    let good = unknown_names("05-03-2026;LOJA;-1,00\n");
    let fail = |app: &Importing| {
        app.store()
            .execute_batch(
                "CREATE TRIGGER provoked BEFORE INSERT ON category_assignments
                 BEGIN SELECT RAISE(ABORT, 'provoked'); END",
            )
            .unwrap();
    };
    fail(&app);
    let failed = app
        .send(IMPORT, good.clone(), Some(&unknown_mapping()))
        .await;
    let status = StatusCode::INTERNAL_SERVER_ERROR;
    assert_problem(&failed, status, "unexpected_error");
    app.store().execute_batch("DROP TRIGGER provoked").unwrap();
    assert!(!has_mapping(&app).await);

    app.import(good.clone(), &unknown_mapping()).await;
    fail(&app);
    let other = Statement::checking()
        .movement("05-04-2026", "OUTRA", -100)
        .exported();
    let columns = mapping(13, "Data lançamento", "Descrição", "Montante");
    let failed = app.send(IMPORT, other, Some(&columns)).await;
    assert_problem(&failed, status, "unexpected_error");

    let money_in = unknown_names("06-03-2026;1,00;5,00\n");
    let swapped = mapping(1, "Data", "Quantia", "Texto");
    let refused = app.send(IMPORT, money_in.clone(), Some(&swapped)).await;
    assert_problem(&refused, StatusCode::CONFLICT, "money_in_unconfirmed");
    app.preview(money_in, Some(&swapped)).await;
    assert_eq!(remembered(&app, good).await, unknown_mapping());
}

// A file that is no statement is told as such, not as another layout.
#[tokio::test]
async fn sp007_a_file_without_a_table_is_refused_with_its_own_reason() {
    let app = Importing::start().await;
    let good = unknown_names("05-03-2026;LOJA;-1,00\n");
    app.import(good, &unknown_mapping()).await;
    for (file, code) in [
        ("only text", "file_not_readable"),
        ("", "file_not_readable"),
        ("Data;Texto;Quantia\n", "file_not_readable"),
        ("PK\u{3}\u{4}rest", "file_type_not_accepted"),
        ("Data;Texto;Quantia\nontem;LOJA;1,00\n", "no_readable_rows"),
    ] {
        let refused = app.send(IMPORT, file.into(), None).await;
        assert_problem(&refused, StatusCode::UNPROCESSABLE_ENTITY, code);
        if code != "no_readable_rows" {
            let refused = app.send(PREVIEW, file.into(), None).await;
            assert_problem(&refused, StatusCode::UNPROCESSABLE_ENTITY, code);
        }
    }
}
