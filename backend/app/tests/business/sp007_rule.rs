//! SP-007 after the review of cycle 07: a mapping is remembered only when every
//! mapped column can be recognised in another file, and no longer than the
//! imports that used it. Invented files built by the test.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping, Importing, IMPORT};
use crate::sp010_contract::import_address;
use crate::sp011_card::with_card;

fn spending(mut mapping: Value) -> Value {
    mapping["positive_is_spending"] = json!(true);
    mapping
}

async fn has_mapping(app: &Importing) -> bool {
    let accounts = body(&app.running.get("/api/accounts").await);
    let mut accounts = accounts.as_array().unwrap().iter();
    let own = accounts.find(|one| one["id"] == app.account.as_str());
    own.unwrap()["has_mapping"].as_bool().unwrap()
}

/// The next file cannot be read without a new choice of columns, and nothing
/// of it is stored.
async fn assert_nothing_is_remembered(app: &Importing, next: &str) {
    assert!(!has_mapping(app).await);
    assert_eq!(app.count("column_mappings"), 0);
    let preview = app.preview(next.into(), None).await;
    assert!(preview.get("remembered_mapping").is_none());
    assert_eq!(preview["layout_changed"], false);
    let before = app.count("transactions");
    let refused = app.send(IMPORT, next.into(), None).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "mapping_required");
    assert_eq!(app.count("transactions"), before);
}

// Review of cycle 07, finding 2: the three files of the report.
#[tokio::test]
async fn sp007_a_column_without_a_name_of_its_own_is_not_remembered() {
    for (first, amount, next, reason) in [
        (
            "Data;Descrição;;Saldo\n05-03-2026;LOJA;12,00;1000,00\n",
            "Coluna 3",
            "Data;Descrição;;Tipo;\n05-04-2026;LOJA;988,00;x;12,00\n",
            "column_without_name",
        ),
        (
            "Data;Descrição;Valor;Valor\n05-03-2026;LOJA;999,00;6,10\n",
            "Valor (2)",
            "Data;Descrição;Valor;Valor;Valor\n05-04-2026;LOJA;1,00;999,00;6,10\n",
            "column_name_repeated",
        ),
        (
            "Data;Descrição;Valor;VALOR\n05-03-2026;LOJA;999,00;6,10\n",
            "Valor",
            "Data;Descrição;Valor;VALOR\n05-04-2026;LOJA;1,00;999,00\n",
            "column_name_repeated",
        ),
    ] {
        let app = with_card().await;
        let chosen = spending(mapping(1, "Data", "Descrição", amount));
        let preview = app.preview(first.into(), Some(&chosen)).await;
        assert_eq!(preview["mapping_not_remembered"], reason);
        let result = app.import(first.into(), &chosen).await;
        assert_eq!(result["mapping_not_remembered"], reason);
        assert_eq!(result["import"]["added_count"], 1);
        assert_nothing_is_remembered(&app, next).await;
    }
}

#[tokio::test]
async fn sp007_a_name_that_is_repeated_in_the_next_file_is_another_layout() {
    let app = with_card().await;
    let first = "Data;Descrição;Valor\n05-03-2026;LOJA;6,10\n";
    let chosen = spending(mapping(1, "Data", "Descrição", "Valor"));
    let result = app.import(first.into(), &chosen).await;
    assert!(result.get("mapping_not_remembered").is_none());
    assert!(has_mapping(&app).await);
    for next in [
        "Data;Descrição;Valor;Moeda;Valor\n05-04-2026;LOJA;1000,00;USD;6,10\n",
        "Data;Descrição;Valor;valor\n05-04-2026;LOJA;1000,00;6,10\n",
    ] {
        let preview = app.preview(next.into(), None).await;
        assert_eq!(preview["layout_changed"], true);
        let refused = app.send(IMPORT, next.into(), None).await;
        assert_problem(&refused, StatusCode::CONFLICT, "layout_changed");
    }
    assert_eq!(app.count("transactions"), 1);
}

// Security of cycle 07, C16: what a header that is none leaves in the store.
#[tokio::test]
async fn sp007_names_that_look_like_data_are_never_stored() {
    for (file, columns) in [
        (
            // No header: refused before anything is looked at (SP-005/TC-4).
            "01-03-2026;MARCADOR UM;-5,00\n05-03-2026;LOJA;-6,10\n",
            ["01-03-2026", "MARCADOR UM", "-5,00"],
        ),
        (
            "MARCADOR;0000 0000 0001;SALDO 9,00\n05-03-2026;LOJA;-6,10\n",
            ["MARCADOR", "0000 0000 0001", "SALDO 9,00"],
        ),
        (
            "Data;Conta 001;Quantia\n05-03-2026;LOJA;-6,10\n",
            ["Data", "Conta 001", "Quantia"],
        ),
    ] {
        let app = Importing::start().await;
        let chosen = mapping(1, columns[0], columns[1], columns[2]);
        if columns[0] == "Data" {
            let result = app.import(file.into(), &chosen).await;
            assert_eq!(result["mapping_not_remembered"], "column_name_like_data");
            assert_nothing_is_remembered(&app, file).await;
        } else {
            let refused = app.send(IMPORT, file.into(), Some(&chosen)).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "header_missing");
            app.assert_nothing_stored();
        }
        let path = app.running.app.data_dir.join("bank-classifier.sqlite");
        let store = std::fs::read(path).unwrap();
        for name in columns.iter().filter(|name| name.len() > 7) {
            let is_there = store
                .windows(name.len())
                .any(|part| part == name.as_bytes());
            assert!(!is_there, "{name} is in the store");
        }
    }
}

#[tokio::test]
async fn sp007_an_import_that_is_not_remembered_forgets_the_earlier_choice() {
    let app = Importing::start().await;
    let good = "Data;Texto;Quantia;\n05-03-2026;LOJA;-1,00;-2,00\n";
    app.import(good.into(), &mapping(1, "Data", "Texto", "Quantia"))
        .await;
    assert!(has_mapping(&app).await);
    // She now takes the amount from the column without a name.
    let other = mapping(1, "Data", "Texto", "Coluna 4");
    let preview = app.preview(good.into(), Some(&other)).await;
    assert!(preview["remembered_mapping"].is_object());
    assert_eq!(preview["mapping_not_remembered"], "column_without_name");
    app.import(good.into(), &other).await;
    assert_nothing_is_remembered(&app, good).await;
}

#[tokio::test]
async fn sp007_a_mapping_already_stored_against_the_rule_is_ignored() {
    let app = Importing::start().await;
    app.store()
        .execute(
            "INSERT INTO column_mappings
             VALUES (?1, 1, 'Data', 'Descrição', 'signed', 'Coluna 3', NULL, NULL, 0,
                 '2026-01-01T00:00:00Z')",
            [&app.account],
        )
        .unwrap();
    assert!(!has_mapping(&app).await);
    let file = "Data;Descrição;;Saldo\n05-03-2026;LOJA;-1,00;1,00\n";
    let preview = app.preview(file.into(), None).await;
    assert!(preview.get("remembered_mapping").is_none());
    assert_eq!(preview["layout_changed"], false);
    let refused = app.send(IMPORT, file.into(), None).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "mapping_required");
}

/// Moves what was imported an hour back: instants are whole seconds.
fn an_hour_passes(app: &Importing) {
    app.store()
        .execute_batch(
            "UPDATE imports SET imported_at =
                 strftime('%Y-%m-%dT%H:%M:%SZ', imported_at, '-1 hour');
             UPDATE column_mappings SET updated_at =
                 strftime('%Y-%m-%dT%H:%M:%SZ', updated_at, '-1 hour');",
        )
        .unwrap();
}

async fn delete(app: &Importing, result: &Value) {
    let address = import_address(result["import"]["id"].as_str().unwrap());
    app.running.delete(&address).await.assert_status_ok();
}

fn statement(date: &str) -> Vec<u8> {
    Statement::checking()
        .movement(date, "LOJA", -100)
        .exported()
}

// Security of cycle 07, C16.
#[tokio::test]
async fn sp007_a_mapping_goes_with_the_last_import_that_used_it() {
    let app = Importing::start().await;
    let old = "Data;Texto;Quantia\n05-01-2026;LOJA;-1,00\n";
    let before = app
        .import(old.into(), &mapping(1, "Data", "Texto", "Quantia"))
        .await;
    an_hour_passes(&app);
    let first = app.import_as_proposed(statement("05-02-2026")).await;
    an_hour_passes(&app);
    // The same choice sent again, as the interface does, and none sent.
    let second = app.import_as_proposed(statement("05-03-2026")).await;
    an_hour_passes(&app);
    let answer = app.send(IMPORT, statement("05-04-2026"), None).await;
    answer.assert_status(StatusCode::CREATED);
    let third = body(&answer);

    for used in [&third, &second] {
        delete(&app, used).await;
        assert!(has_mapping(&app).await);
    }
    delete(&app, &first).await;
    assert!(!has_mapping(&app).await);
    assert_eq!(app.count("column_mappings"), 0);
    assert_eq!(app.count("imports"), 1);
    delete(&app, &before).await;
}

// QA of cycle 08, finding 6: instants are whole seconds, and an import of the
// same second as the one that brought the mapping was taken for one that used
// it.
#[tokio::test]
async fn sp007_the_mapping_of_a_wrong_file_goes_with_it_however_fast_it_was_deleted() {
    for is_later in [false, true] {
        let app = Importing::start().await;
        let right = "Data;Texto;Quantia\n05-01-2026;LOJA;-1,00\n";
        app.import(right.into(), &mapping(1, "Data", "Texto", "Quantia"))
            .await;
        if is_later {
            an_hour_passes(&app);
        }
        // Several in a row, each with the columns of the one before changed.
        let wrong = app.import_as_proposed(statement("05-02-2026")).await;
        delete(&app, &wrong).await;
        assert!(!has_mapping(&app).await, "later: {is_later}");
        assert_eq!(
            app.preview(right.into(), None).await["layout_changed"],
            false
        );

        // One that used the mapping keeps it, whichever of the two is deleted.
        let first = app.import_as_proposed(statement("05-03-2026")).await;
        let second = app.import_as_proposed(statement("05-04-2026")).await;
        let third = app.send(IMPORT, statement("05-05-2026"), None).await;
        delete(&app, &first).await;
        assert!(has_mapping(&app).await);
        delete(&app, &body(&third)).await;
        assert!(has_mapping(&app).await);
        delete(&app, &second).await;
        assert!(!has_mapping(&app).await);
    }
}

#[tokio::test]
async fn sp007_deleting_in_one_account_leaves_the_mapping_of_another() {
    let mut app = Importing::start().await;
    let first = app.import_as_proposed(statement("05-02-2026")).await;
    app.account = crate::sp003_upload::new_account(&app.running, "Outra").await;
    app.import_as_proposed(statement("06-02-2026")).await;
    delete(&app, &first).await;
    assert!(has_mapping(&app).await);
    assert_eq!(app.count("column_mappings"), 1);
}
