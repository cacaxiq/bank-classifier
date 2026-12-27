//! S-001/AC-2, AC-3, AC-7, AC-8, AC-9, AC-12, AC-13 (API side) and SP-003/TC-1,
//! TC-3, TC-4 and TC-7, with invented files built by the test.

use std::path::Path;

use axum::http::StatusCode;
use axum_test::multipart::{MultipartForm, Part};
use axum_test::TestResponse;
use bank_classifier::platform::settings::StatementLimits;
use bank_classifier::testing::statements::{encode, Statement, TextEncoding, TEXT_ENCODINGS};
use rusqlite::Connection;
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_upload::{new_account, ROUTES};

pub const PREVIEW: &str = "/api/imports/preview";
pub const IMPORT: &str = "/api/imports";
const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

/// The application with one account.
pub struct Importing {
    pub running: Running,
    pub account: String,
}

impl Importing {
    pub async fn start() -> Self {
        Self::on(Running::start()).await
    }

    pub async fn on(running: Running) -> Self {
        let account = new_account(&running, "Conta à ordem").await;
        Importing { running, account }
    }

    pub async fn send(&self, route: &str, file: Vec<u8>, mapping: Option<&Value>) -> TestResponse {
        self.running
            .post_form(route, self.form(file, mapping))
            .await
    }

    pub fn form(&self, file: Vec<u8>, mapping: Option<&Value>) -> MultipartForm {
        let form = MultipartForm::new()
            .add_text("account_id", &self.account)
            .add_part("file", Part::bytes(file).file_name("extrato março.csv"));
        match mapping {
            Some(mapping) => form.add_text("mapping", mapping),
            None => form,
        }
    }

    /// Imports a file that is mostly money in, as confirmed by the person.
    pub async fn import_confirmed(&self, file: Vec<u8>, mapping: &Value) -> Value {
        let form = self
            .form(file, Some(mapping))
            .add_text("money_in_confirmed", "true");
        let answer = self.running.post_form(IMPORT, form).await;
        answer.assert_status(StatusCode::CREATED);
        body(&answer)
    }

    pub async fn preview(&self, file: Vec<u8>, mapping: Option<&Value>) -> Value {
        let answer = self.send(PREVIEW, file, mapping).await;
        answer.assert_status_ok();
        body(&answer)
    }

    pub async fn import(&self, file: Vec<u8>, mapping: &Value) -> Value {
        let answer = self.send(IMPORT, file, Some(mapping)).await;
        answer.assert_status(StatusCode::CREATED);
        body(&answer)
    }

    /// Accepts the mapping that the preview shows, and confirms the account when
    /// the preview says that the file is in another one.
    pub async fn import_as_proposed(&self, file: Vec<u8>) -> Value {
        let preview = self.preview(file.clone(), None).await;
        let is_elsewhere = preview["found_in_other_account"].is_object();
        let form = self
            .form(file, Some(mapping_shown(&preview)))
            .add_text("other_account_confirmed", is_elsewhere.to_string());
        let answer = self.running.post_form(IMPORT, form).await;
        answer.assert_status(StatusCode::CREATED);
        body(&answer)
    }

    pub fn store(&self) -> Connection {
        Connection::open(self.running.app.data_dir.join("bank-classifier.sqlite")).unwrap()
    }

    /// Row number, date, description and cents of what is stored.
    fn stored(&self) -> Vec<(u32, String, String, i64)> {
        self.store()
            .prepare(
                "SELECT row_number, movement_date, description, amount_cents
                 FROM transactions ORDER BY row_number",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    pub fn count(&self, table: &str) -> u32 {
        self.store()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    pub fn assert_nothing_stored(&self) {
        for table in ["imports", "transactions", "category_assignments"] {
            assert_eq!(self.count(table), 0, "{table}");
        }
    }
}

pub fn body(answer: &TestResponse) -> Value {
    serde_json::from_str(&answer.text()).unwrap()
}

/// The mapping a preview reads the file with when none was sent: remembered,
/// or else proposed.
pub fn mapping_shown(preview: &Value) -> &Value {
    match preview.get("proposed_mapping") {
        Some(proposed) => proposed,
        None => &preview["remembered_mapping"],
    }
}

pub fn mapping(header_row: u32, date: &str, description: &str, amount: &str) -> Value {
    json!({
        "header_row": header_row,
        "date_column": date,
        "description_column": description,
        "amount_mode": "signed",
        "amount_column": amount,
        "positive_is_spending": false
    })
}

fn stored(row: u32, date: &str, description: &str, cents: i64) -> (u32, String, String, i64) {
    (row, date.into(), description.into(), cents)
}

// S-001/AC-2
#[tokio::test]
async fn s001_ac2_a_file_with_unknown_names_shows_its_rows_and_asks_for_the_columns() {
    let app = Importing::start().await;
    let rows: Vec<_> = (1..=12)
        .map(|day| format!("{day:02}/03/2026;LOJA {day};-1,00"))
        .collect();
    let file = [&["Dia;Texto;Quantia".to_string()], &rows[..]]
        .concat()
        .join("\n");
    let preview = app.preview(file.clone().into(), None).await;
    let first: Vec<Vec<&str>> = rows[..10]
        .iter()
        .map(|row| row.split(';').collect())
        .collect();
    assert_eq!(
        preview,
        json!({
            "file_kind": "csv",
            "header_row": 1,
            "columns": ["Dia", "Texto", "Quantia"],
            "sample_rows": first,
            "ignored_line_count": 0,
            "layout_changed": false,
            "sign_undecided": false
        })
    );

    let chosen = mapping(1, "Dia", "Texto", "Quantia");
    let preview = app.preview(file.into(), Some(&chosen)).await;
    assert_eq!(preview["sample_rows"], json!(first));
    let interpreted = preview["interpreted_rows"].as_array().unwrap();
    assert_eq!(interpreted.len(), 10);
    assert_eq!(
        interpreted[0],
        json!({
            "row_number": 2,
            "movement_date": "2026-03-01",
            "description": "LOJA 1",
            "amount_cents": -100,
            "direction": "out"
        })
    );
    app.assert_nothing_stored();
}

// S-001/AC-3
#[tokio::test]
async fn s001_ac3_every_row_becomes_one_transaction() {
    let app = Importing::start().await;
    let file = "Dia;Texto;Quantia\r\n\
                05-03-2026;LOJA;-1.234,56\r\n\
                05/03/2026;ORDENADO;1.500\r\n\
                06-03-2026;NADA;0,00\r\n";
    let chosen = mapping(1, "Dia", "Texto", "Quantia");
    let result = app.import(file.into(), &chosen).await;
    let import = &result["import"];
    assert_eq!(
        result,
        json!({
            "import": {
                "id": import["id"],
                "account_id": app.account,
                "account_name": "Conta à ordem",
                "file_name": "extrato março.csv",
                "imported_at": import["imported_at"],
                "added_count": 3,
                "skipped_count": 0,
                "rejected_count": 0,
                "transaction_count": 3
            },
            "mapping_used": chosen,
            "rejected_rows": []
        })
    );
    assert_eq!(import["imported_at"].as_str().unwrap().len(), 20);
    assert_eq!(
        app.stored(),
        [
            stored(2, "2026-03-05", "LOJA", -123_456),
            stored(3, "2026-03-05", "ORDENADO", 150_000),
            stored(4, "2026-03-06", "NADA", 0),
        ]
    );

    // Every one has a category; no rule knows the shop and "NADA".
    let by_default: u32 = app
        .store()
        .query_row(
            "SELECT count(*) FROM categorized_transactions
             WHERE category_name = 'Por categorizar' AND source = 'default'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(by_default, 2);
    assert_eq!(app.count("category_assignments"), 3);
    let accounts = body(&app.running.get("/api/accounts").await);
    assert_eq!(accounts[0]["transaction_count"], 3);
    assert_eq!(accounts[0]["has_mapping"], true);
    assert_eq!(app.count("column_mappings"), 1);
}

// SP-003, Behavior 7: rows equal to each other are different movements.
#[tokio::test]
async fn sp003_equal_rows_are_all_kept() {
    let app = Importing::start().await;
    let file = Statement::card()
        .movement("05-03-2026", "PORTAGEM", -125)
        .movement("05-03-2026", "PORTAGEM", -125)
        .exported();
    let result = app.import_as_proposed(file).await;
    assert_eq!(result["import"]["added_count"], 2);
    assert_eq!(app.count("transactions"), 2);
}

// S-001/AC-7
#[tokio::test]
async fn s001_ac7_unreadable_rows_are_left_out_and_told_with_the_reason() {
    let app = Importing::start().await;
    let statement = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .line("06-03-2026;06-03-2026;CAFÉ;ver nota;Débito;1.00")
        .line("07-03-2026;07-03-2026;  ;-2.00;Débito;1.00")
        .movement("04-03-2026", "ORDENADO", 5_000)
        .line(";;Saldo final;10.00;;");
    let first = u32::try_from(statement.first_row()).unwrap();
    let file = statement.exported();

    let rejected = [
        (first + 1, "amount_unreadable"),
        (first + 2, "description_missing"),
        (first + 4, "date_unreadable"),
    ];
    let preview = app.preview(file.clone(), None).await;
    for (row, reason) in rejected {
        let index = (row - first) as usize;
        assert_eq!(
            preview["interpreted_rows"][index],
            json!({ "row_number": row, "reject_reason": reason })
        );
    }

    let result = app.import_as_proposed(file).await;
    assert_eq!(result["import"]["added_count"], 2);
    assert_eq!(result["import"]["rejected_count"], 3);
    let told: Vec<_> = result["rejected_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["row_number"].as_u64().unwrap() as u32,
                row["reason"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(told, rejected);
    assert_eq!(
        result["rejected_rows"][2]["cells"],
        json!(["", "", "Saldo final", "10.00", "", ""])
    );
    assert_eq!(
        app.stored(),
        [
            stored(first, "2026-03-05", "LOJA", -100),
            stored(first + 3, "2026-03-04", "ORDENADO", 5_000),
        ]
    );
}

// S-001/AC-8
#[tokio::test]
async fn s001_ac8_a_file_that_is_no_csv_is_refused_and_nothing_is_stored() {
    let app = Importing::start().await;
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01".to_vec();
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    for (file, code) in [
        (png, "file_type_not_accepted"),
        (b"PK\x03\x04rest".to_vec(), "file_type_not_accepted"),
        (Vec::new(), "file_not_readable"),
        (b"only text".to_vec(), "file_not_readable"),
        (b"Data;Montante;Texto\n".to_vec(), "file_not_readable"),
        (
            "Data;Descrição;Montante\n".as_bytes().to_vec(),
            "file_not_readable",
        ),
    ] {
        for route in ROUTES {
            let refused = app.send(route, file.clone(), Some(&chosen)).await;
            assert_problem(&refused, UNPROCESSABLE, code);
        }
    }
    app.assert_nothing_stored();
}

// S-001/AC-8: the limits inside the file.
#[tokio::test]
async fn s001_ac8_a_file_with_too_many_lines_fields_or_characters_is_too_large() {
    let running = Running::start_with_limits(StatementLimits {
        lines: 5,
        fields: 4,
        characters: 20,
        ..StatementLimits::default()
    });
    let app = Importing::on(running).await;
    let header = "Data;Descrição;Montante\n";
    let row = "05-03-2026;LOJA;-1,00\n";
    for file in [
        format!("{header}{}", row.repeat(5)),
        format!("{header}{row};;;;\n"),
        format!("{header}05-03-2026;{};1,00\n", "L".repeat(21)),
    ] {
        for route in ROUTES {
            let chosen = mapping(1, "Data", "Descrição", "Montante");
            let refused = app.send(route, file.clone().into(), Some(&chosen)).await;
            assert_problem(&refused, StatusCode::PAYLOAD_TOO_LARGE, "file_too_large");
        }
    }
    let at_the_limits = format!("{header}{}", row.repeat(4));
    app.preview(at_the_limits.into(), None).await;
    app.assert_nothing_stored();
}

// Security of cycle 08, C22: one such date hid the real months and filled the
// lists of months.
#[tokio::test]
async fn sp003_a_row_with_a_date_that_no_statement_has_is_left_out() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\n01-01-0001;LOJA;-1,00\n31-12-1989;LOJA;-1,00\n\
                01-01-1990;LOJA;-2,00\n05-03-2026;LOJA;-3,00\n31-12-9999;LOJA;-1,00\n";
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    let preview = app.preview(file.into(), Some(&chosen)).await;
    let reasons: Vec<_> = preview["interpreted_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["reject_reason"].as_str())
        .collect();
    let refused = Some("date_unreadable");
    assert_eq!(reasons, [refused, refused, None, None, refused]);
    let result = app.import(file.into(), &chosen).await;
    assert_eq!(result["import"]["added_count"], 2);
    let rejected = result["rejected_rows"].as_array().unwrap();
    let told = |row: &Value| row["reason"] == "date_unreadable";
    assert!(rejected.len() == 3 && rejected.iter().all(told));
    let months = body(&app.running.get("/api/reports/months").await);
    assert_eq!(months, json!({ "months": ["2026-03", "1990-01"] }));
}

// S-001/AC-9
#[tokio::test]
async fn s001_ac9_accents_in_windows_1252_are_intact() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "FARMÁCIA SÃO JOÃO", -1_050)
        .bytes(TextEncoding::Windows1252);
    app.import_as_proposed(file).await;
    assert_eq!(app.stored()[0].2, "FARMÁCIA SÃO JOÃO");
    let normalized: String = app
        .store()
        .query_row(
            "SELECT normalized_description FROM transactions",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(normalized, "farmacia sao joao");
}

// S-001/AC-12
#[tokio::test]
async fn s001_ac12_the_real_structure_is_read_without_indicating_anything() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "COMPRA  0000 FARMÁCIA   SÃO JOÃO  ", -123_456)
        .movement("04-03-2026", "TRF P/ NOME INVENTADO ", -5)
        .movement("01-03-2026", "ORDENADO", 100_000)
        .exported();
    let preview = app.preview(file.clone(), None).await;
    assert_eq!(preview["header_row"], 13);
    assert_eq!(preview["ignored_line_count"], 12);
    assert_eq!(preview["sample_rows"].as_array().unwrap().len(), 3);
    let result = app.import_as_proposed(file).await;
    assert_eq!(result["import"]["rejected_count"], 0);
    assert_eq!(
        app.stored(),
        [
            stored(14, "2026-03-05", "COMPRA 0000 FARMÁCIA SÃO JOÃO", -123_456),
            stored(15, "2026-03-04", "TRF P/ NOME INVENTADO", -5),
            stored(16, "2026-03-01", "ORDENADO", 100_000),
        ]
    );
}

// S-001/AC-13
#[tokio::test]
async fn s001_ac13_the_columns_are_proposed_and_each_can_be_changed() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .line("05-03-2026;06-03-2026;LOJA;-1.00;Débito;10.00")
        .exported();
    let preview = app.preview(file.clone(), None).await;
    let proposed = mapping(13, "Data lançamento", "Descrição", "Montante");
    assert_eq!(preview["proposed_mapping"], proposed);
    assert_eq!(
        preview["interpreted_rows"][0]["movement_date"],
        "2026-03-05"
    );

    let changed = mapping(13, "Data valor", "Tipo", "Saldo");
    let preview = app.preview(file.clone(), Some(&changed)).await;
    assert_eq!(
        preview["interpreted_rows"],
        json!([{
            "row_number": 14,
            "movement_date": "2026-03-06",
            "description": "Débito",
            "amount_cents": 1_000,
            "direction": "in"
        }])
    );
    // The balance is positive, so it is confirmed (SP-004, Behavior 9).
    let result = app.import_confirmed(file, &changed).await;
    assert_eq!(result["mapping_used"], changed);
    assert_eq!(app.stored(), [stored(14, "2026-03-06", "Débito", 1_000)]);
}

// SP-003, Behavior 5
#[tokio::test]
async fn sp003_a_mapping_that_does_not_fit_the_file_is_refused() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .exported();
    for wrong in [
        // Account data, no such line, and a column the header does not have.
        mapping(3, "Data lançamento", "Descrição", "Montante"),
        mapping(99, "Data lançamento", "Descrição", "Montante"),
        mapping(13, "Data", "Descrição", "Montante"),
        mapping(13, "Data lançamento", "descrição", "Montante"),
    ] {
        for route in ROUTES {
            let refused = app.send(route, file.clone(), Some(&wrong)).await;
            assert_problem(&refused, UNPROCESSABLE, "mapping_invalid");
        }
    }
    let without = app.send(IMPORT, file, None).await;
    assert_problem(&without, UNPROCESSABLE, "mapping_required");
    app.assert_nothing_stored();
}

// SP-003, Behavior 7
#[tokio::test]
async fn sp003_a_file_without_a_readable_row_stores_nothing() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .exported();
    let wrong = mapping(13, "Tipo", "Descrição", "Montante");
    let refused = app.send(IMPORT, file.clone(), Some(&wrong)).await;
    assert_problem(&refused, UNPROCESSABLE, "no_readable_rows");
    let preview = app.preview(file, Some(&wrong)).await;
    assert_eq!(
        preview["interpreted_rows"][0]["reject_reason"],
        "date_unreadable"
    );
    app.assert_nothing_stored();
}

// SP-003, Behavior 4a: one decimal convention for the whole file.
#[tokio::test]
async fn sp003_the_preview_reads_amounts_as_the_whole_file_says() {
    let app = Importing::start().await;
    let mut file = "Data;Descrição;Montante\n".to_string();
    file += &"05-03-2026;LOJA;1.500\n".repeat(20);
    let as_points = app.preview(file.clone().into(), None).await;
    assert_eq!(
        as_points["interpreted_rows"][0]["reject_reason"],
        "amount_unreadable"
    );
    file += "05-03-2026;LOJA;2,00\n";
    let as_commas = app.preview(file.into(), None).await;
    assert_eq!(as_commas["interpreted_rows"][0]["amount_cents"], 150_000);
}

// SP-003/TC-1
#[tokio::test]
async fn sp003_tc1_an_import_that_fails_half_way_leaves_nothing() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "LOJA", -100)
        .movement("04-03-2026", "LOJA", -100)
        .movement("03-03-2026", "LOJA", -100)
        .exported();
    for (table, limit) in [("transactions", 1), ("category_assignments", 2)] {
        app.store()
            .execute_batch(&format!(
                "CREATE TRIGGER provoked BEFORE INSERT ON {table}
                 WHEN (SELECT count(*) FROM {table}) >= {limit}
                 BEGIN SELECT RAISE(ABORT, 'provoked'); END;"
            ))
            .unwrap();
        let proposed = app.preview(file.clone(), None).await["proposed_mapping"].clone();
        let failed = app.send(IMPORT, file.clone(), Some(&proposed)).await;
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        assert_problem(&failed, status, "unexpected_error");
        app.assert_nothing_stored();
        app.store().execute_batch("DROP TRIGGER provoked").unwrap();
    }
    let result = app.import_as_proposed(file).await;
    assert_eq!(result["import"]["added_count"], 3);
    assert_eq!(app.count("category_assignments"), 3);
}

// SP-003/TC-3
#[tokio::test]
async fn sp003_tc3_seven_encodings_give_one_answer() {
    let app = Importing::start().await;
    let statement = Statement::checking()
        .movement("05-03-2026", "FARMÁCIA SÃO JOÃO", -1_050)
        .movement("04-03-2026", "AÇÚCAR € ", 7);
    let expected = app.preview(statement.exported(), None).await;
    for encoding in TEXT_ENCODINGS {
        let preview = app.preview(statement.bytes(encoding), None).await;
        assert_eq!(preview, expected, "{encoding:?}");
    }

    let mut cut = statement.exported();
    cut.pop();
    let text = statement.text();
    let mixed = [
        encode(&text, TextEncoding::Utf16Le),
        encode(&text, TextEncoding::Utf16Be),
    ]
    .concat();
    for file in [b"\x89PNG\r\n\x1a\n\0\0\0\r".to_vec(), cut, mixed] {
        let refused = app.send(PREVIEW, file, None).await;
        assert_problem(&refused, UNPROCESSABLE, "file_type_not_accepted");
    }
}

// SP-003/TC-4
#[tokio::test]
async fn sp003_tc4_the_header_of_the_card_export_is_on_line_11() {
    let app = Importing::start().await;
    let file = Statement::card()
        .movement("05-03-2026", "LOJA", 1_000)
        .movement("04-03-2026", "PAGAMENTO", -1_000)
        .exported();
    let preview = app.preview(file, None).await;
    assert_eq!(preview["header_row"], 11);
    assert_eq!(preview["ignored_line_count"], 10);
    assert_eq!(
        preview["columns"],
        json!([
            "Data de lançamento",
            "Data valor",
            "Descrição",
            "Rede",
            "Montante"
        ])
    );
    assert_eq!(
        preview["proposed_mapping"],
        mapping(11, "Data de lançamento", "Descrição", "Montante")
    );
}

// SP-003/TC-7
#[tokio::test]
async fn sp003_tc7_a_lone_quote_or_separator_spoils_at_most_its_own_row() {
    let app = Importing::start().await;
    let statement = Statement::checking()
        .movement("06-03-2026", "\"LOJA SEM FIM", -100)
        .movement("05-03-2026", "LOJA; SUL", -200)
        .movement("04-03-2026", "ORDENADO", 300);
    let first = u32::try_from(statement.first_row()).unwrap();
    let result = app.import_as_proposed(statement.exported()).await;
    assert_eq!(
        app.stored(),
        [
            stored(first, "2026-03-06", "\"LOJA SEM FIM", -100),
            stored(first + 2, "2026-03-04", "ORDENADO", 300),
        ]
    );
    let rejected = result["rejected_rows"].as_array().unwrap();
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0]["row_number"], first + 1);
    assert_eq!(rejected[0]["reason"], "amount_unreadable");
    assert_eq!(rejected[0]["cells"].as_array().unwrap().len(), 7);
}

// SP-003, "Depends on": no statement file is committed, in any encoding.
#[test]
fn sp003_the_fixture_folders_hold_no_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for folder in ["backend/app/tests/fixtures", "web/e2e/fixtures"] {
        // Git does not keep an empty folder.
        let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
            continue;
        };
        for entry in entries {
            let name = entry.unwrap().file_name();
            assert_eq!(name, ".gitkeep", "in {folder}: build the file in the test");
        }
    }
}
