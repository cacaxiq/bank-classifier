//! Invented `.xlsx` files, part by part, so that a test can write what no
//! library agrees to write.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::ZipWriter;

const TYPES: &str = "http://schemas.openxmlformats.org";
/// The style of the cells with a date: format 14 of Excel.
const DATE_STYLE: u32 = 1;
/// A length of time, `[h]:mm:ss`.
const DURATION_STYLE: u32 = 2;

#[derive(Debug, Clone, Copy)]
pub enum Cell<'a> {
    /// Nothing is written.
    Missing,
    Text(&'a str),
    /// The number as it is in the file.
    Number(&'a str),
    /// The days since the beginning of the count of the workbook.
    Date(&'a str),
    Duration(&'a str),
    IsoDate(&'a str),
    /// The formula, and the value stored for it when there is one.
    Formula(&'a str, Option<&'a str>),
    /// The same, with a text as its value.
    TextFormula(&'a str, &'a str),
    Truth(bool),
    Error(&'a str),
    /// A format and nothing else.
    OnlyFormat,
}

/// A workbook being written.
#[derive(Clone, Default)]
pub struct Workbook {
    /// Name, state and content.
    sheets: Vec<(String, &'static str, String)>,
    is_1904: bool,
    parts: Vec<(String, Vec<u8>)>,
}

impl Workbook {
    /// One visible sheet with these rows, from the first line on.
    pub fn of(rows: &[&[Cell]]) -> Self {
        Workbook::default().sheet("Folha1", "visible", &sheet_xml(1, rows))
    }

    /// Adds a sheet after the others; `state` as Excel writes it.
    pub fn sheet(mut self, name: &str, state: &'static str, xml: &str) -> Self {
        self.sheets.push((name.into(), state, xml.into()));
        self
    }

    /// The dates count from 1904, as in old workbooks made on a Mac.
    pub fn counting_from_1904(mut self) -> Self {
        self.is_1904 = true;
        self
    }

    /// Adds a part, or replaces the one with that name.
    pub fn part(mut self, name: &str, content: impl Into<Vec<u8>>) -> Self {
        self.parts.push((name.into(), content.into()));
        self
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut parts = vec![
            (
                "_rels/.rels".to_string(),
                relationships(&[("rId1".into(), "officeDocument", "xl/workbook.xml".into())]),
            ),
            ("xl/workbook.xml".to_string(), self.workbook_xml()),
            ("xl/styles.xml".to_string(), styles_xml()),
        ];
        let targets: Vec<_> = (1..=self.sheets.len())
            .map(|index| {
                let target = format!("worksheets/sheet{index}.xml");
                (format!("rId{index}"), "worksheet", target)
            })
            .collect();
        parts.push(("xl/_rels/workbook.xml.rels".into(), relationships(&targets)));
        for (index, (_, _, xml)) in (1..).zip(&self.sheets) {
            parts.push((format!("xl/worksheets/sheet{index}.xml"), xml.clone()));
        }
        let mut parts: Vec<_> = parts
            .into_iter()
            .map(|(name, xml)| (name, xml.into_bytes()))
            .filter(|(name, _)| self.parts.iter().all(|(other, _)| other != name))
            .collect();
        parts.extend(self.parts.iter().cloned());
        archive(&parts)
    }

    fn workbook_xml(&self) -> String {
        let sheets: String = (1..)
            .zip(&self.sheets)
            .map(|(id, (name, state, _))| {
                format!(r#"<sheet name="{name}" sheetId="{id}" state="{state}" r:id="rId{id}"/>"#)
            })
            .collect();
        format!(
            r#"<workbook xmlns="{TYPES}/spreadsheetml/2006/main" xmlns:r="{TYPES}/officeDocument/2006/relationships"><workbookPr date1904="{}"/><sheets>{sheets}</sheets></workbook>"#,
            u8::from(self.is_1904)
        )
    }
}

/// The content of a sheet whose first row has this number.
pub fn sheet_xml(first: u32, rows: &[&[Cell]]) -> String {
    let rows: String = (first..)
        .zip(rows)
        .map(|(number, cells)| {
            let cells: String = (0..)
                .zip(*cells)
                .map(|(column, cell)| cell_xml(&reference(number, column), cell))
                .collect();
            format!(r#"<row r="{number}">{cells}</row>"#)
        })
        .collect();
    sheet_of(&rows)
}

/// A sheet with `rows` written as they are.
pub fn sheet_of(rows: &str) -> String {
    format!(
        r#"<worksheet xmlns="{TYPES}/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>"#
    )
}

/// An archive with these entries, compressed.
pub fn archive(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts {
        writer
            .start_file(name.as_str(), SimpleFileOptions::default())
            .expect("an entry");
        writer.write_all(content).expect("its content");
    }
    writer.finish().expect("the archive").into_inner()
}

/// `B7`, for the second column of the line 7.
fn reference(row: u32, column: u32) -> String {
    let letter = |index: u32| char::from(b'A' + u8::try_from(index).expect("a letter"));
    match column / 26 {
        0 => format!("{}{row}", letter(column)),
        first => format!("{}{}{row}", letter(first - 1), letter(column % 26)),
    }
}

fn cell_xml(at: &str, cell: &Cell) -> String {
    let styled = |style, value| format!(r#"<c r="{at}" s="{style}"><v>{value}</v></c>"#);
    let typed = |kind, value: &str| format!(r#"<c r="{at}" t="{kind}"><v>{value}</v></c>"#);
    match cell {
        Cell::Missing => String::new(),
        Cell::Text(text) => {
            let text = escape(text);
            format!(r#"<c r="{at}" t="inlineStr"><is><t xml:space="preserve">{text}</t></is></c>"#)
        }
        Cell::Number(number) => format!(r#"<c r="{at}"><v>{number}</v></c>"#),
        Cell::Date(days) => styled(DATE_STYLE, days),
        Cell::Duration(days) => styled(DURATION_STYLE, days),
        Cell::IsoDate(text) => typed("d", text),
        Cell::Formula(formula, stored) => {
            let stored = stored.map_or(String::new(), |value| format!("<v>{value}</v>"));
            format!(r#"<c r="{at}"><f>{}</f>{stored}</c>"#, escape(formula))
        }
        Cell::TextFormula(formula, stored) => format!(
            r#"<c r="{at}" t="str"><f>{}</f><v>{}</v></c>"#,
            escape(formula),
            escape(stored)
        ),
        Cell::Truth(value) => typed("b", if *value { "1" } else { "0" }),
        Cell::Error(code) => typed("e", code),
        Cell::OnlyFormat => format!(r#"<c r="{at}" s="{DATE_STYLE}"/>"#),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn relationships(targets: &[(String, &str, String)]) -> String {
    let targets: String = targets
        .iter()
        .map(|(id, kind, target)| {
            format!(
                r#"<Relationship Id="{id}" Type="{TYPES}/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#
            )
        })
        .collect();
    format!(
        r#"<Relationships xmlns="{TYPES}/package/2006/relationships">{targets}</Relationships>"#
    )
}

fn styles_xml() -> String {
    format!(
        r#"<styleSheet xmlns="{TYPES}/spreadsheetml/2006/main"><cellXfs count="3"><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="46"/></cellXfs></styleSheet>"#
    )
}
