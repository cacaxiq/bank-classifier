//! SP-005: the spreadsheets kept in the repository. They are invented, written
//! by `write_the_fixtures_again` and, for `.xls`, converted by the LibreOffice
//! of whoever runs it, because no approved library writes that format.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;

use calamine::{Reader, Xls, Xlsx};
use rust_xlsxwriter::{
    DocProperties, ExcelDateTime, Format, Formula, Workbook, Worksheet, XlsxError,
};

const BACKEND: &str = "backend/app/tests/fixtures";
const WEB: &str = "web/e2e/fixtures";
/// The movements of `synthetic-5000-movements.xlsx`.
pub const LARGE: u32 = 5_000;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A spreadsheet of the tests of this package.
pub fn fixture(name: &str) -> Vec<u8> {
    fs::read(root().join(BACKEND).join(name)).unwrap_or_else(|_| panic!("{name} is missing"))
}

/// A new workbook that says nothing of who made it, or when.
pub fn workbook() -> Workbook {
    let mut workbook = Workbook::new();
    let day = ExcelDateTime::from_ymd(2026, 1, 1).unwrap();
    workbook.set_properties(&DocProperties::new().set_creation_datetime(&day));
    workbook
}

/// Writes a row of `sheet`, whose first cell is a date.
pub fn movement(
    sheet: &mut Worksheet,
    row: u32,
    (year, month, day): (u16, u8, u8),
    description: &str,
    amounts: &[Option<f64>],
) -> Result<(), XlsxError> {
    let date = Format::new().set_num_format("dd/mm/yyyy");
    let money = Format::new().set_num_format("#,##0.00");
    let day = ExcelDateTime::from_ymd(year, month, day)?;
    sheet.write_with_format(row, 0, &day, &date)?;
    sheet.write(row, 1, description)?;
    for (column, amount) in (2..).zip(amounts) {
        if let Some(amount) = amount {
            sheet.write_with_format(row, column, *amount, &money)?;
        }
    }
    Ok(())
}

/// A title, a holder and an account number above the table, and a sentence
/// below it. The header is on line 6 and the movements on lines 7 to 11.
pub fn statement() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    let sheet = workbook.add_worksheet().set_name("Movimentos")?;
    sheet.write(0, 0, "Banco Inventado")?;
    sheet.write(1, 0, "Titular")?;
    sheet.write(1, 1, "TITULAR INVENTADO")?;
    sheet.write(2, 0, "Conta")?;
    sheet.write(2, 1, "00000000000")?;
    sheet.write(3, 0, "Saldo")?;
    sheet.write(3, 1, 987_001.01)?;
    sheet.write_row(5, 0, ["Data lançamento", "Descrição", "Montante", "Saldo"])?;
    for (row, date, description, amount, balance) in [
        (6, (2026, 3, 5), "SUPERMERCADO INVENTADO", -45.1, 1_000.0),
        (7, (2026, 3, 4), "ORDENADO INVENTADO", 1_234.56, 1_045.1),
        (8, (2026, 3, 3), "FARMÁCIA SÃO JOÃO", -1_050.5, -189.46),
        (9, (2026, 3, 2), "CAFÉ INVENTADO", -0.8, 861.04),
        (10, (2026, 3, 1), "=1+1", -3.0, 861.84),
    ] {
        movement(
            sheet,
            row,
            date,
            description,
            &[Some(amount), Some(balance)],
        )?;
    }
    sheet.write(12, 0, "Documento inventado, sem valor")?;
    Ok(workbook)
}

/// Money out and money in, each in its column, as positive numbers.
pub fn debit_credit() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    let sheet = workbook.add_worksheet().set_name("Movimentos")?;
    sheet.write_row(0, 0, ["Data", "Descrição", "Débito", "Crédito", "Saldo"])?;
    for (row, date, description, debit, credit) in [
        (1, (2026, 3, 5), "SUPERMERCADO INVENTADO", Some(45.1), None),
        (2, (2026, 3, 4), "ORDENADO INVENTADO", None, Some(1_234.56)),
        (3, (2026, 3, 3), "CAFÉ INVENTADO", Some(0.8), Some(0.0)),
        (4, (2026, 3, 2), "LINHA COM OS DOIS", Some(1.0), Some(2.0)),
    ] {
        movement(sheet, row, date, description, &[debit, credit, Some(100.0)])?;
    }
    Ok(workbook)
}

pub fn large() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    let sheet = workbook.add_worksheet().set_name("Movimentos")?;
    sheet.write_row(0, 0, ["Data", "Descrição", "Montante"])?;
    for row in 1..=LARGE {
        let month = u8::try_from(row % 12 + 1).unwrap();
        let day = u8::try_from(row % 28 + 1).unwrap();
        let cents = i32::try_from(row).unwrap();
        let amount = f64::from(if row % 10 == 0 { cents } else { -cents }) / 100.0;
        let description = format!("LOJA INVENTADA {}", row % 97);
        movement(
            sheet,
            row,
            (2025, month, day),
            &description,
            &[Some(amount)],
        )?;
    }
    Ok(workbook)
}

/// A hidden sheet first; then formulas with their values.
fn formulas() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    let hidden = workbook.add_worksheet().set_name("Escondida")?;
    hidden.set_hidden(true);
    hidden.write(0, 0, "ESCONDIDO")?;
    let sheet = workbook.add_worksheet().set_name("Movimentos")?;
    sheet.set_active(true);
    sheet.write_row(0, 0, ["Data", "Descrição", "Montante"])?;
    movement(sheet, 1, (2026, 3, 5), "LOJA", &[])?;
    sheet.write_formula(1, 2, Formula::new("=-(1+1.5)").set_result("-2.5"))?;
    movement(sheet, 2, (2026, 3, 4), "x", &[Some(-1.0)])?;
    // LibreOffice does not calculate a text when it only converts: it writes 0.
    sheet.write_formula(2, 1, Formula::new("=\"CAFÉ\"&\" SUL\""))?;
    movement(sheet, 3, (2026, 3, 3), "ERRO", &[])?;
    sheet.write_formula(3, 2, Formula::new("=1/0").set_result("#DIV/0!"))?;
    Ok(workbook)
}

/// One cell at each end of each sheet.
fn far_cells() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    for name in ["Um", "Dois"] {
        let sheet = workbook.add_worksheet().set_name(name)?;
        sheet.write(0, 0, "a")?;
        sheet.write(65_535, 255, "b")?;
    }
    Ok(workbook)
}

/// Nothing in the first two rows nor in the first column.
fn away_from_the_corner() -> Result<Workbook, XlsxError> {
    let mut workbook = workbook();
    let sheet = workbook.add_worksheet().set_name("Folha1")?;
    sheet.write_row(2, 1, ["a", "b"])?;
    sheet.write(4, 2, 1.5)?;
    Ok(workbook)
}

type Build = fn() -> Result<Workbook, XlsxError>;

#[test]
#[ignore = "writes the files of the repository, with LibreOffice"]
fn write_the_fixtures_again() {
    let folder = tempfile::tempdir().unwrap();
    let files: [(&str, &str, Build); 8] = [
        (WEB, "synthetic-statement.xlsx", statement),
        (WEB, "synthetic-debit-credit.xlsx", debit_credit),
        (WEB, "synthetic-5000-movements.xlsx", large),
        (WEB, "synthetic-statement.xls", statement),
        (BACKEND, "synthetic-statement.xls", statement),
        (BACKEND, "synthetic-formulas.xls", formulas),
        (BACKEND, "synthetic-far-cells.xls", far_cells),
        (BACKEND, "synthetic-away.xls", away_from_the_corner),
    ];
    for (target, name, build) in files {
        let source = folder.path().join(name).with_extension("xlsx");
        build().unwrap().save(&source).unwrap();
        if name.ends_with(".xls") {
            let converted = Command::new("soffice")
                .env("HOME", folder.path())
                .args(["--headless", "--convert-to", "xls:MS Excel 97", "--outdir"])
                .arg(folder.path())
                .arg(&source)
                .output()
                .unwrap();
            assert!(converted.status.success());
        }
        fs::create_dir_all(root().join(target)).unwrap();
        fs::copy(folder.path().join(name), root().join(target).join(name)).unwrap();
    }
}

// SP-005/TC-2
#[test]
fn sp005_tc2_no_spreadsheet_says_who_made_it_or_where() {
    let mut names = Vec::new();
    for folder in [BACKEND, WEB] {
        for entry in fs::read_dir(root().join(folder)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if name == ".gitkeep" {
                continue;
            }
            let file = fs::read(entry.path()).unwrap();
            assert!(name.starts_with("synthetic-"), "{folder}/{name}");
            let properties = if name.ends_with(".xls") {
                assert_no_user_name(&file);
                let mut workbook = Xls::new(Cursor::new(file)).unwrap();
                workbook.workbook_properties().unwrap()
            } else {
                assert!(name.ends_with(".xlsx"), "{folder}/{name}");
                let mut workbook = Xlsx::new(Cursor::new(file)).unwrap();
                workbook.workbook_properties().unwrap()
            };
            let told = [
                &properties.creator,
                &properties.last_modified_by,
                &properties.company,
                &properties.manager,
            ];
            let is_told =
                |text: &&&Option<String>| text.as_ref().is_some_and(|text| !text.is_empty());
            assert_eq!(told.iter().filter(is_told).count(), 0, "{folder}/{name}");
            names.push(name);
        }
    }
    assert_eq!(names.len(), 8);
}

/// An `.xls` has also the name of who saved it in a record of its own, filled
/// with spaces to 112 bytes. LibreOffice writes its own name there.
fn assert_no_user_name(file: &[u8]) {
    const RECORD: [u8; 4] = [0x5C, 0, 0x70, 0];
    let start = file.windows(4).position(|one| one == RECORD).unwrap() + 4;
    let text = String::from_utf8_lossy(&file[start..start + 112]);
    let printed: String = text.chars().filter(char::is_ascii_alphanumeric).collect();
    assert!(
        printed.starts_with("Calc") && printed.len() <= 5,
        "{printed}"
    );
}
