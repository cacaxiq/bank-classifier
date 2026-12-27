//! S-002/AC-6, AC-7, AC-11, AC-12 (API side) and SP-004/TC-4 to TC-7: the same
//! movement is never imported twice, and a file that is mostly money in needs
//! a confirmation. Invented files built by the test.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{body, mapping, Importing, IMPORT};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};

/// Added, skipped and rejected.
fn counts(result: &Value) -> [u64; 3] {
    ["added_count", "skipped_count", "rejected_count"]
        .map(|name| result["import"][name].as_u64().unwrap())
}

// S-002/AC-6
#[tokio::test]
async fn s002_ac6_movements_already_imported_are_skipped_and_told() {
    let app = Importing::start().await;
    let shared = [
        ("20-03-2026", "LOJA B", -200),
        ("16-03-2026", "LOJA A", -100),
    ];
    let with = |file: Statement, rows: &[(&str, &str, i64)]| {
        rows.iter().fold(file, |file, (date, text, cents)| {
            file.movement(date, text, *cents)
        })
    };
    let march = with(Statement::checking(), &shared).movement("02-03-2026", "LOJA A", -100);
    let later = Statement::checking()
        .movement("10-04-2026", "LOJA A", -100)
        .movement("01-04-2026", "LOJA C", -300);
    let later = with(later, &shared).line("15-03-2026;15-03-2026;LOJA D;ver nota;Débito;1.00");

    let first = app.import_as_proposed(march.exported()).await;
    assert_eq!(counts(&first), [3, 0, 0]);
    let second = app.import_as_proposed(later.exported()).await;
    assert_eq!(counts(&second), [2, 2, 1]);
    assert_eq!(second["import"]["transaction_count"], 2);
    assert_eq!(app.count("transactions"), 5);
    assert_eq!(app.count("category_assignments"), 5);
}

// S-002/AC-7 and AC-11
#[tokio::test]
async fn s002_ac7_ac11_equal_movements_are_compared_by_count() {
    let app = Importing::start().await;
    let coffees = |count: usize| {
        (0..count)
            .fold(Statement::checking(), |file, _| {
                file.movement("20-03-2026", "CAFE CENTRAL", -120)
            })
            .exported()
    };
    assert_eq!(counts(&app.import_as_proposed(coffees(1)).await), [1, 0, 0]);
    assert_eq!(counts(&app.import_as_proposed(coffees(2)).await), [1, 1, 0]);
    assert_eq!(counts(&app.import_as_proposed(coffees(2)).await), [0, 2, 0]);
    assert_eq!(counts(&app.import_as_proposed(coffees(1)).await), [0, 1, 0]);
    assert_eq!(app.count("transactions"), 2);

    let other = Importing::start().await;
    let first = other.import_as_proposed(coffees(2)).await;
    assert_eq!(counts(&first), [2, 0, 0], "two coffees stay two");
}

// Behavior 8: date, amount and the exact description make two rows equal.
#[tokio::test]
async fn sp004_a_row_that_differs_in_one_field_is_another_movement() {
    let app = Importing::start().await;
    let one = |date: &str, text: &str, cents: i64| {
        Statement::checking().movement(date, text, cents).exported()
    };
    app.import_as_proposed(one("20-03-2026", "CAFÉ CENTRAL", -120))
        .await;
    for file in [
        one("21-03-2026", "CAFÉ CENTRAL", -120),
        one("20-03-2026", "CAFÉ CENTRAL", -121),
        one("20-03-2026", "CAFE CENTRAL", -120),
        one("20-03-2026", "Café Central", -120),
    ] {
        assert_eq!(counts(&app.import_as_proposed(file).await), [1, 0, 0]);
    }
    // The spaces are not part of what is read.
    let spaced = one("20-03-2026", " CAFÉ   CENTRAL ", -120);
    assert_eq!(counts(&app.import_as_proposed(spaced).await), [0, 1, 0]);
}

// S-002/AC-12
#[tokio::test]
async fn s002_ac12_overlapping_files_give_each_movement_once_in_any_order() {
    // The two equal coffees are in the days that the first two files share.
    let january = [
        ("20-01-2026", "LOJA C", -300),
        ("18-01-2026", "CAFE CENTRAL", -120),
        ("18-01-2026", "CAFE CENTRAL", -120),
        ("02-01-2026", "LOJA A", -100),
    ];
    let february = [
        ("20-02-2026", "LOJA C", -300),
        ("16-02-2026", "TRF DE VENCIMENTO", 90_000),
        ("20-01-2026", "LOJA C", -300),
        ("18-01-2026", "CAFE CENTRAL", -120),
        ("18-01-2026", "CAFE CENTRAL", -120),
    ];
    let march = [
        ("05-03-2026", "LOJA A", -100),
        ("20-02-2026", "LOJA C", -300),
        ("16-02-2026", "TRF DE VENCIMENTO", 90_000),
    ];
    // Each file has other balances, because each starts from its newest row.
    let export = |rows: &[(&str, &str, i64)]| {
        rows.iter()
            .fold(Statement::checking(), |file, (date, text, cents)| {
                file.movement(date, text, *cents)
            })
            .exported()
    };
    let files = [export(&january), export(&february), export(&march)];
    let mut app = Importing::start().await;
    for (position, order) in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ]
    .iter()
    .enumerate()
    {
        app.account = new_account(&app.running, &format!("Conta {position}")).await;
        let mut added = 0;
        for file in order {
            added += counts(&app.import_as_proposed(files[*file].clone()).await)[0];
        }
        assert_eq!(added, 7, "{order:?}");
        let mut statement = app.store();
        let held: Vec<(String, String, u32)> = statement
            .transaction()
            .unwrap()
            .prepare(
                "SELECT movement_date, description, count(*) FROM transactions
                 WHERE account_id = ?1 GROUP BY 1, 2 ORDER BY 1, 2",
            )
            .unwrap()
            .query_map([&app.account], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let held: Vec<_> = held
            .iter()
            .map(|(date, text, count)| (date.as_str(), text.as_str(), *count))
            .collect();
        assert_eq!(
            held,
            [
                ("2026-01-02", "LOJA A", 1),
                ("2026-01-18", "CAFE CENTRAL", 2),
                ("2026-01-20", "LOJA C", 1),
                ("2026-02-16", "TRF DE VENCIMENTO", 1),
                ("2026-02-20", "LOJA C", 1),
                ("2026-03-05", "LOJA A", 1),
            ],
            "{order:?}"
        );
    }
}

// SP-004/TC-4
#[tokio::test]
async fn sp004_tc4_a_file_that_is_mostly_money_in_needs_the_confirmation() {
    let app = Importing::start().await;
    let card = Statement::card()
        .movement("05-03-2026", "LOJA A", 1_000)
        .movement("04-03-2026", "LOJA B", 2_000)
        .movement("03-03-2026", "PAGAMENTO", -3_000)
        .exported();
    let debits = "Data;Descrição;Débito;Entradas\n\
                  05-03-2026;LOJA C;10,00;\n\
                  04-03-2026;ORDENADO;;90,00\n\
                  03-03-2026;LOJA D;20,00;\n";
    for (file, columns, expected) in [
        (
            card,
            mapping(11, "Data de lançamento", "Descrição", "Montante"),
            [3, 0, 0],
        ),
        (
            debits.into(),
            mapping(1, "Data", "Descrição", "Débito"),
            [2, 0, 1],
        ),
    ] {
        let before = app.count("transactions");
        let imports = app.count("imports");
        let preview = app.preview(file.clone(), Some(&columns)).await;
        assert_eq!(preview["mostly_money_in"], true);

        let without = app.send(IMPORT, file.clone(), Some(&columns)).await;
        assert_problem(&without, StatusCode::CONFLICT, "money_in_unconfirmed");
        let denied = app
            .form(file.clone(), Some(&columns))
            .add_text("money_in_confirmed", "false");
        let denied = app.running.post_form(IMPORT, denied).await;
        assert_problem(&denied, StatusCode::CONFLICT, "money_in_unconfirmed");
        assert_eq!(app.count("transactions"), before);
        assert_eq!(app.count("imports"), imports);

        let result = app.import_confirmed(file, &columns).await;
        assert_eq!(counts(&result), expected);
    }
    // As read: no sign is changed. The card adds up to nothing.
    let sum = body(&app.running.get(TRANSACTIONS).await)["sum_cents"].clone();
    assert_eq!(sum, 3_000);
}

// SP-004/TC-4: nothing is asked when half or less is money in.
#[tokio::test]
async fn sp004_tc4_other_files_are_not_asked_for_a_confirmation() {
    let app = Importing::start().await;
    let half = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .movement("04-03-2026", "NADA", 0)
        .movement("03-03-2026", "ORDENADO", 90_000);
    let more_out = half.clone().movement("02-03-2026", "LOJA", -1);
    for file in [half, more_out] {
        let preview = app.preview(file.exported(), None).await;
        assert_eq!(preview["mostly_money_in"], false);
        app.import_as_proposed(file.exported()).await;
    }
}

// Behavior 9: the whole file is judged, not the rows shown, and nothing is
// said when no mapping applies.
#[tokio::test]
async fn sp004_the_preview_judges_the_whole_file_with_the_mapping_in_use() {
    let app = Importing::start().await;
    let first_rows = (0..10).fold(Statement::checking(), |file, _| {
        file.movement("20-03-2026", "LOJA", -100)
    });
    let file = (0..11).fold(first_rows, |file, _| {
        file.movement("10-03-2026", "ENTRADA", 100)
    });
    let preview = app.preview(file.exported(), None).await;
    // The first row of money in comes after them (SP-011, Behavior 2a).
    assert_eq!(preview["interpreted_rows"].as_array().unwrap().len(), 11);
    assert_eq!(preview["mostly_money_in"], true);

    let unknown = "Dia;Texto;Quantia\n05-03-2026;ENTRADA;1,00\n";
    let preview = app.preview(unknown.into(), None).await;
    assert!(preview.get("interpreted_rows").is_none());
    assert!(preview.get("mostly_money_in").is_none());
}

// Behavior 9: `no_readable_rows` is judged first.
#[tokio::test]
async fn sp004_a_file_without_a_readable_row_says_so_and_not_that_it_is_money_in() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\nontem;ENTRADA;1,00\n";
    let columns = mapping(1, "Data", "Descrição", "Montante");
    let preview = app.preview(file.into(), Some(&columns)).await;
    assert_eq!(preview["mostly_money_in"], false);
    let refused = app.send(IMPORT, file.into(), Some(&columns)).await;
    assert_problem(
        &refused,
        StatusCode::UNPROCESSABLE_ENTITY,
        "no_readable_rows",
    );
}

// SP-004/TC-5
#[tokio::test]
async fn sp004_tc5_without_a_balance_two_identical_rows_are_both_kept_once() {
    let app = Importing::start().await;
    let file = Statement::card()
        .movement("05-03-2026", "PORTAGEM", 125)
        .movement("05-03-2026", "PORTAGEM", 125)
        .exported();
    let columns = mapping(11, "Data de lançamento", "Descrição", "Montante");
    let first = app.import_confirmed(file.clone(), &columns).await;
    assert_eq!(counts(&first), [2, 0, 0]);
    let second = app.import_confirmed(file, &columns).await;
    assert_eq!(counts(&second), [0, 2, 0]);
}

// SP-004/TC-6
#[tokio::test]
async fn sp004_tc6_a_movement_of_another_account_is_no_duplicate() {
    let mut app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .exported();
    app.import_as_proposed(file.clone()).await;
    app.account = new_account(&app.running, "Outra conta").await;
    let other = app.import_as_proposed(file.clone()).await;
    assert_eq!(counts(&other), [1, 0, 0]);
    let again = app.import_as_proposed(file).await;
    assert_eq!(counts(&again), [0, 1, 0]);
}

// SP-004/TC-7
#[tokio::test]
async fn sp004_tc7_the_same_file_again_changes_neither_the_list_nor_the_summary() {
    let app = Importing::start().await;
    // Not in date order: the rows of a file never have to be.
    let file = Statement::checking()
        .movement("05-03-2026", "COMPRA CONTINENTE", -4_510)
        .movement("28-03-2026", "TRF DE VENCIMENTO", 150_000)
        .movement("01-03-2026", "COMPRA 0000 LOJA INVENTADA", -999)
        .exported();
    app.import_as_proposed(file.clone()).await;
    let list = app.running.get(TRANSACTIONS).await.text();
    let summary = app.running.get(SUMMARY).await.text();

    let again = app.import_as_proposed(file).await;
    assert_eq!(counts(&again), [0, 3, 0]);
    assert_eq!(again["import"]["transaction_count"], 0);
    assert_eq!(again["rejected_rows"], json!([]));
    assert_eq!(app.running.get(TRANSACTIONS).await.text(), list);
    assert_eq!(app.running.get(SUMMARY).await.text(), summary);
}

// Behavior 8: compared inside the unit of work.
#[tokio::test]
async fn sp004_two_imports_at_the_same_moment_do_not_add_a_movement_twice() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .movement("04-03-2026", "LOJA", -200)
        .exported();
    let results = tokio::join!(
        app.import_as_proposed(file.clone()),
        app.import_as_proposed(file.clone()),
        app.import_as_proposed(file)
    );
    let added = [results.0, results.1, results.2].map(|result| counts(&result)[0]);
    assert_eq!(added.iter().sum::<u64>(), 2);
    assert_eq!(app.count("transactions"), 2);
}
