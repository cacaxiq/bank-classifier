//! SP-005: spreadsheets, through the API. S-002/AC-1, AC-9 and SP-005/TC-1,
//! TC-11, TC-12. Files built by the test, or the invented ones of the fixtures.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, TcpListener};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use bank_classifier::platform::settings::StatementLimits;
use bank_classifier::testing::workbooks::{archive, sheet_of, sheet_xml, Cell, Workbook as Book};
use rust_xlsxwriter::{Workbook, XlsxError};
use serde_json::{json, Value};

#[cfg(unix)]
use crate::process::{data_folder, logged, RunningProcess};
use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, mapping, mapping_shown, Importing, IMPORT, PREVIEW};
use crate::sp003_upload::ROUTES;
use crate::sp005_fixtures::{fixture, large, statement, workbook, LARGE};

const UNPROCESSABLE: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;
const TOO_LARGE: StatusCode = StatusCode::PAYLOAD_TOO_LARGE;

fn saved(workbook: Result<Workbook, XlsxError>) -> Vec<u8> {
    workbook.unwrap().save_to_buffer().unwrap()
}

/// Date, description and cents of what is stored, by line.
fn stored(app: &Importing) -> Vec<(String, String, i64)> {
    app.store()
        .prepare(
            "SELECT movement_date, description, amount_cents FROM transactions
             ORDER BY row_number",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The line and the reason of each row left out.
fn left_out(result: &Value) -> Vec<(u64, &str)> {
    let rows = result["rejected_rows"].as_array().unwrap().iter();
    rows.map(|row| {
        let reason = row["reason"].as_str().unwrap();
        (row["row_number"].as_u64().unwrap(), reason)
    })
    .collect()
}

// S-002/AC-1
#[tokio::test]
async fn s002_ac1_an_excel_file_of_either_format_is_read_like_a_csv() {
    for (file, kind) in [
        (saved(statement()), "xlsx"),
        (fixture("synthetic-statement.xls"), "xls"),
    ] {
        let app = Importing::start().await;
        let preview = app.preview(file.clone(), None).await;
        assert_eq!(preview["file_kind"], kind);
        assert_eq!(preview["header_row"], 6);
        let columns = ["Data lançamento", "Descrição", "Montante", "Saldo"];
        assert_eq!(preview["columns"], json!(columns));
        assert_eq!(
            preview["sample_rows"][1],
            json!(["04-03-2026", "ORDENADO INVENTADO", "1234.56", "1045.1"])
        );
        assert_eq!(preview["ignored_line_count"], 5);
        assert_eq!(preview["readable_row_count"], 5);
        let proposed = mapping(6, columns[0], columns[1], columns[2]);
        assert_eq!(preview["proposed_mapping"], proposed);
        for secret in ["TITULAR", "00000000000", "987001"] {
            assert!(!preview.to_string().contains(secret), "{secret}");
        }

        let result = app.import(file.clone(), &proposed).await;
        assert_eq!(result["import"]["rejected_count"], 0);
        let of = |date: &str, text: &str, cents| (date.to_string(), text.to_string(), cents);
        let expected = [
            of("2026-03-05", "SUPERMERCADO INVENTADO", -4_510),
            of("2026-03-04", "ORDENADO INVENTADO", 123_456),
            of("2026-03-03", "FARMÁCIA SÃO JOÃO", -105_050),
            of("2026-03-02", "CAFÉ INVENTADO", -80),
            // S-002/AC-9: plain text.
            of("2026-03-01", "=1+1", -300),
        ];
        assert_eq!(stored(&app), expected);
        // Remembered, and the same movements are known in the other format.
        let other = match kind {
            "xls" => saved(statement()),
            _ => fixture("synthetic-statement.xls"),
        };
        let again = app.send(IMPORT, other, None).await;
        again.assert_status(StatusCode::CREATED);
        assert_eq!(body(&again)["import"]["skipped_count"], 5);
    }
}

/// The parts of a workbook with a macro, and with a link to another file.
fn with_macro_and_link(book: Book, address: &str) -> Vec<u8> {
    let link = format!(
        "<Relationships><Relationship Id=\"rId1\" Type=\"externalLinkPath\" \
         Target=\"{address}\" TargetMode=\"External\"/></Relationships>"
    );
    book.part("xl/vbaProject.bin", "MACRO INVENTADA")
        .part("xl/externalLinks/externalLink1.xml", "<externalLink/>")
        .part("xl/externalLinks/_rels/externalLink1.xml.rels", link)
        .bytes()
}

// S-002/AC-9
#[tokio::test]
async fn s002_ac9_nothing_in_a_workbook_is_run_calculated_or_fetched() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = format!("http://{}/outro.xlsx", listener.local_addr().unwrap());
    let fetch = format!("WEBSERVICE(\"{address}\")");
    let header = ["Data", "Descrição", "Montante"].map(Cell::Text);
    let rows: [&[Cell]; 7] = [
        &header,
        // The value stored, whatever the formula would give.
        &[
            Cell::Date("46086"),
            Cell::Text("=1+1"),
            Cell::Formula("1+1", Some("-7.25")),
        ],
        &[
            Cell::Formula("TODAY()", Some("46085")),
            Cell::TextFormula(&fetch, "LOJA"),
            Cell::Number("-1"),
        ],
        &[
            Cell::Formula("TODAY()", None),
            Cell::Text("SEM DATA"),
            Cell::Number("-2"),
        ],
        &[
            Cell::Date("46084"),
            Cell::Text("SEM MONTANTE"),
            Cell::Formula(&fetch, None),
        ],
        &[
            Cell::Date("46084"),
            Cell::Text("ERRO"),
            Cell::Error("#REF!"),
        ],
        &[
            Cell::Date("46083"),
            Cell::Formula("SEGREDO!A1", None),
            Cell::Number("-3"),
        ],
    ];
    let app = Importing::start().await;
    let file = with_macro_and_link(Book::of(&rows), &address);
    let proposed = mapping(1, "Data", "Descrição", "Montante");
    let preview = app.send(PREVIEW, file.clone(), None).await;
    assert_eq!(body(&preview)["proposed_mapping"], proposed);
    let result = app.import(file, &proposed).await;
    let of = |date: &str, text: &str, cents| (date.to_string(), text.to_string(), cents);
    // A number without the format of a date is not guessed to be one.
    assert_eq!(stored(&app), [of("2026-03-05", "=1+1", -725)]);
    let expected = [
        (3, "date_unreadable"),
        (4, "date_unreadable"),
        (5, "amount_unreadable"),
        (6, "amount_unreadable"),
        (7, "description_missing"),
    ];
    assert_eq!(left_out(&result), expected);
    for text in ["TODAY", "WEBSERVICE", "SEGREDO", "MACRO", "outro.xlsx"] {
        assert!(!preview.text().contains(text), "{text}");
        assert!(!result.to_string().contains(text), "{text}");
    }
    let nobody = listener.accept().unwrap_err();
    assert_eq!(nobody.kind(), ErrorKind::WouldBlock, "something connected");
}

// Numbers kept as text, and one column with both.
#[tokio::test]
async fn sp005_every_doubt_about_an_amount_or_a_date_is_a_row_that_is_seen() {
    let rows: [&[Cell]; 9] = [
        &["Data", "Descrição", "Montante"].map(Cell::Text),
        &[
            Cell::Text("05-03-2026"),
            Cell::Text("A"),
            Cell::Text("-1.234,56"),
        ],
        &[Cell::Date("46086"), Cell::Text("B"), Cell::Number("-12.34")],
        // Not twelve thousand, although another text has a comma.
        &[Cell::Date("46086"), Cell::Text("C"), Cell::Number("12.345")],
        &[Cell::Date("46086"), Cell::Text("D"), Cell::Text("12.34")],
        &[Cell::Date("46086"), Cell::Text("E"), Cell::Date("46086")],
        &[Cell::Date("46086"), Cell::Text("F"), Cell::Duration("1.5")],
        &[Cell::Number("46086"), Cell::Text("G"), Cell::Number("-1")],
        &[
            Cell::Text("2026-03-05"),
            Cell::Text("H"),
            Cell::Number("-8.1000000001"),
        ],
    ];
    let app = Importing::start().await;
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    let result = app.import(Book::of(&rows).bytes(), &chosen).await;
    let amounts: Vec<_> = stored(&app)
        .into_iter()
        .map(|(date, text, cents)| {
            assert_eq!(date, "2026-03-05");
            (text, cents)
        })
        .collect();
    let of = |text: &str, cents| (text.to_string(), cents);
    assert_eq!(amounts, [of("A", -123_456), of("B", -1_234), of("H", -810)]);
    let expected = [
        (4, "amount_unreadable"),
        (5, "amount_unreadable"),
        (6, "amount_unreadable"),
        (7, "amount_unreadable"),
        (8, "date_unreadable"),
    ];
    assert_eq!(left_out(&result), expected);
}

/// What the entry of `archive_of_101_mb` holds.
const INFLATED: u32 = 101 * 1024 * 1024;

/// Less than half a megabyte in the file.
fn archive_of_101_mb() -> Vec<u8> {
    Book::of(&[&[Cell::Text("a")]])
        .part("xl/sharedStrings.xml", vec![b' '; INFLATED as usize])
        .bytes()
}

/// The same, whose entry says that it holds 10 bytes.
fn lying(mut file: Vec<u8>) -> Vec<u8> {
    const DECLARED: u32 = 10;
    let real = INFLATED.to_le_bytes();
    let mut changed = 0;
    for at in 0..file.len() - 4 {
        if file[at..at + 4] == real {
            file[at..at + 4].copy_from_slice(&DECLARED.to_le_bytes());
            changed += 1;
        }
    }
    assert!(changed == 2 && file.len() < 500_000);
    file
}

/// The records that say how the file is calculated, taken for one with more
/// merged cells than it has: the library panics.
fn file_that_makes_the_library_panic() -> Vec<u8> {
    let mut file = fixture("synthetic-statement.xls");
    let record = [0x10, 0, 8, 0, 0x2D, 0x43, 0x1C, 0xEB];
    let at = file.windows(8).position(|one| one == record).unwrap();
    file[at] = 0xE5;
    file
}

/// A file, and what it is refused with: the status, the code and the cause in
/// the log.
type Hostile = (Vec<u8>, u16, &'static str, &'static str);

fn hostile_files() -> Vec<Hostile> {
    let one = |xml: &str| Book::default().sheet("a", "visible", xml).bytes();
    let far = one(&sheet_of(
        "<row r=\"1048576\"><c r=\"XFD1048576\"><v>1</v></c></row>",
    ));
    let nested = "<x>".repeat(2_000_000);
    let deep = one(&sheet_of(&format!("<row><c r=\"A1\"><v>1{nested}")));
    let many: Vec<_> = (0..1_001)
        .map(|index| (format!("{index}"), vec![b'a']))
        .collect();
    let large = archive_of_101_mb();
    vec![
        (large.clone(), 413, "file_too_large", "too_much_content"),
        // The archive library stops at the size declared, in both readings.
        (
            lying(large),
            422,
            "file_not_readable",
            "workbook_unreadable",
        ),
        (archive(&many), 413, "file_too_large", "too_many_entries"),
        (far, 413, "file_too_large", "too_many_lines"),
        (deep, 422, "file_not_readable", "workbook_unreadable"),
        (
            file_that_makes_the_library_panic(),
            422,
            "file_not_readable",
            "reader_panicked",
        ),
        (
            fixture("synthetic-far-cells.xls"),
            413,
            "file_too_large",
            "too_many_cells",
        ),
    ]
}

// SP-005/TC-1
#[tokio::test]
async fn sp005_tc1_a_hostile_file_is_refused_and_nothing_is_stored() {
    let app = Importing::start().await;
    let chosen = mapping(1, "Data", "Descrição", "Montante");
    for (file, status, code, _) in hostile_files() {
        let status = StatusCode::from_u16(status).unwrap();
        for route in ROUTES {
            let refused = app.send(route, file.clone(), Some(&chosen)).await;
            assert_problem(&refused, status, code);
        }
        app.running.get("/api/health").await.assert_status_ok();
    }
    app.assert_nothing_stored();
}

// SP-005/TC-1 with the real process, which is still there after each file.
#[cfg(unix)]
#[test]
fn sp005_tc1_the_process_keeps_answering_and_logs_why() {
    let files = hostile_files();
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    let chosen = mapping(1, "Data", "Descrição", "Montante").to_string();
    for (file, status, code, _) in &files {
        for route in ROUTES {
            let parts = [
                ("account_id", account.as_bytes()),
                ("file", file),
                ("mapping", chosen.as_bytes()),
            ];
            let (found, answer) = process.post_statement(route, &parts);
            let answer: Value = serde_json::from_str(&answer).unwrap();
            assert_eq!((found, answer["code"].as_str().unwrap()), (*status, *code));
            assert_eq!(process.session_status().as_deref(), Some("204"));
        }
        let (health, _) = process.send_json("GET", "/api/health", &Value::Null);
        assert_eq!(health, 200);
    }
    let (_, imports) = process.send_json("GET", "/api/imports", &Value::Null);
    assert_eq!(imports["total_count"], 0);

    let output = process.stop("INT");
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let causes: Vec<_> = logged(&output.stdout)
        .into_iter()
        .filter(|line| line["event"] == "import_refused")
        .map(|line| line["cause"].as_str().unwrap().to_string())
        .collect();
    let expected: Vec<_> = files.iter().flat_map(|file| [file.3, file.3]).collect();
    assert_eq!(causes, expected);
}

// SP-005, Behavior 2
#[tokio::test]
async fn sp005_a_spreadsheet_that_takes_too_long_is_not_readable() {
    let running = Running::start_with_limits(StatementLimits {
        reading_time: Duration::ZERO,
        ..StatementLimits::default()
    });
    let app = Importing::on(running).await;
    let refused = app.send(PREVIEW, saved(statement()), None).await;
    assert_problem(&refused, UNPROCESSABLE, "file_not_readable");
    // It is the limit of spreadsheets only.
    let csv = "Data;Descrição;Montante\n05-03-2026;LOJA;-1,00\n";
    app.preview(csv.into(), None).await;
}

#[tokio::test]
async fn sp005_a_spreadsheet_over_a_limit_is_too_large() {
    let running = Running::start_with_limits(StatementLimits {
        lines: 10,
        ..StatementLimits::default()
    });
    let app = Importing::on(running).await;
    for file in [saved(statement()), fixture("synthetic-statement.xls")] {
        let refused = app.send(PREVIEW, file, None).await;
        assert_problem(&refused, TOO_LARGE, "file_too_large");
    }
}

// SP-005/TC-11
#[tokio::test]
async fn sp005_tc11_a_file_that_only_has_the_name_of_an_excel_file_is_refused() {
    let app = Importing::start().await;
    let page = "<html><body><table><tr><td>Data</td><td>Descrição</td><td>Montante</td></tr>\n\
                <tr><td>05-03-2026</td><td>LOJA</td><td>-1,00</td></tr></table></body></html>";
    let word = archive(&[("word/document.xml".into(), b"<document/>".to_vec())]);
    let binary = archive(&[("xl/workbook.bin".into(), b"\0".to_vec())]);
    for file in [page.into(), word, binary, b"PK\x05\x06".to_vec()] {
        for route in ROUTES {
            let chosen = mapping(1, "Data", "Descrição", "Montante");
            let refused = app.send(route, file.clone(), Some(&chosen)).await;
            assert_problem(&refused, UNPROCESSABLE, "file_type_not_accepted");
        }
    }
    app.assert_nothing_stored();
}

#[tokio::test]
async fn sp005_a_workbook_with_only_hidden_sheets_is_not_readable() {
    let xml = sheet_xml(1, &[&["Data", "Descrição", "Montante"].map(Cell::Text)]);
    let hidden = Book::default().sheet("a", "hidden", &xml).bytes();
    let app = Importing::start().await;
    let refused = app.send(PREVIEW, hidden, None).await;
    assert_problem(&refused, UNPROCESSABLE, "file_not_readable");
}

// QA of cycle 10, finding 5
#[tokio::test]
async fn qa5_the_preview_tells_the_sheet_and_how_many_others_were_not_read() {
    let of = |text| {
        let header = ["Data", "Descrição", "Montante"].map(Cell::Text);
        let row = [Cell::Date("46086"), Cell::Text(text), Cell::Number("-1")];
        sheet_xml(1, &[&header, &row])
    };
    let app = Importing::start().await;
    let march = Book::default().sheet("Março", "visible", &of("A"));
    let empty = march.clone().sheet("Folha2", "visible", &sheet_of(""));
    let two = empty.clone().sheet("Abril", "visible", &of("ABRIL"));
    for (book, unread) in [(march, 0), (empty, 0), (two, 1)] {
        let preview = app.preview(book.bytes(), None).await;
        let expected = json!({ "name": "Março", "unread_count": unread });
        assert_eq!(preview["sheet"], expected);
        assert!(!preview.to_string().contains("ABRIL"));
    }
    let old = app.preview(fixture("synthetic-statement.xls"), None).await;
    assert_eq!(
        old["sheet"],
        json!({ "name": "Movimentos", "unread_count": 0 })
    );
    let csv = "Data;Descrição;Montante\n05-03-2026;LOJA;-1,00\n";
    assert!(app.preview(csv.into(), None).await.get("sheet").is_none());
}

// SP-005/TC-12: the dates that Excel shows, in both counts.
#[tokio::test]
async fn sp005_tc12_a_workbook_that_counts_from_1904_has_the_dates_that_excel_shows() {
    let rows: [&[Cell]; 2] = [
        &["Data", "Descrição", "Montante"].map(Cell::Text),
        &[Cell::Date("44624"), Cell::Text("LOJA"), Cell::Number("-1")],
    ];
    for (book, date) in [
        (Book::of(&rows), "2022-03-04"),
        (Book::of(&rows).counting_from_1904(), "2026-03-05"),
    ] {
        let app = Importing::start().await;
        app.import_as_proposed(book.bytes()).await;
        assert_eq!(stored(&app)[0].0, date);
    }
}

// SP-005/TC-12: measured and printed, as in `sp004_times`; the target is in the
// build that is delivered. `cargo test --release --test business sp005_tc12_times
// -- --nocapture`
#[tokio::test]
async fn sp005_tc12_times() {
    let app = Importing::start().await;
    let held: String = (0..20_000)
        .map(|row| {
            format!(
                "{:02}-{:02}-2024;COMPRA {row};-1,00\n",
                row % 28 + 1,
                row % 12 + 1
            )
        })
        .collect();
    let held = format!("Data;Descrição;Montante\n{held}");
    app.import(held.into(), &mapping(1, "Data", "Descrição", "Montante"))
        .await;
    let file = saved(large());
    let started = Instant::now();
    let preview = app.preview(file.clone(), None).await;
    println!("{LARGE} rows of .xlsx previewed: {:?}", started.elapsed());
    let started = Instant::now();
    let result = app.import(file, mapping_shown(&preview)).await;
    let taken = started.elapsed();
    assert_eq!(result["import"]["added_count"], LARGE);
    println!("{LARGE} rows of .xlsx imported beside 20000: {taken:?} (target 10 s)");

    let mut rows = workbook();
    let sheet = rows.add_worksheet();
    sheet
        .write_row(0, 0, ["Data", "Descrição", "Montante"])
        .unwrap();
    for row in 1..50_000_u32 {
        let text = format!("LOJA INVENTADA {row}");
        sheet.write(row, 0, "05-03-2026").unwrap();
        sheet.write(row, 1, text).unwrap();
        sheet.write(row, 2, -1.25).unwrap();
    }
    let file = saved(Ok(rows));
    let started = Instant::now();
    let preview = app.preview(file, None).await;
    assert_eq!(preview["readable_row_count"], 49_999);
    println!(
        "50000 rows of .xlsx previewed: {:?} (limit 20 s)",
        started.elapsed()
    );
}
