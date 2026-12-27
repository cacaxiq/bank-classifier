//! Finding the table and proposing the mapping (SP-003, Behavior 4). Works on
//! lines of text fields and knows nothing of a file format or of a bank.

use std::collections::HashSet;

use super::mapping::{ColumnMapping, NotRemembered};
use super::statement::{StatementLine, StatementUnreadable};
use crate::shared::normalize;

/// The header is looked for among this many lines with content.
const LINES_SEARCHED: usize = 50;
const MIN_HEADER_FIELDS: usize = 3;
const MAX_COLUMN_NAME_LENGTH: usize = 200;

/// The header names known for each role, normalized, in order of preference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnNames {
    pub date: Vec<String>,
    pub description: Vec<String>,
    pub amount: Vec<String>,
}

/// Where the known header names come from.
pub trait ColumnNameSource {
    fn column_names(&self) -> ColumnNames;
}

/// The table of a statement file. Of the lines outside it only the number is
/// here: they hold the account number and the balances.
pub struct StatementTable {
    /// The line number of the header in the file.
    pub header_row: u32,
    /// The texts of the header, as they are in the file.
    pub header: Vec<String>,
    /// The names of the columns, each different from the others.
    pub columns: Vec<String>,
    pub rows: Vec<StatementLine>,
    pub ignored_line_count: u32,
    /// When the names of the three columns are known.
    pub proposed_mapping: Option<ColumnMapping>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableRefused {
    Unreadable(StatementUnreadable),
    /// The line chosen as the header cannot be one.
    HeaderInvalid,
}

/// Finds the table in the lines of a file. The header is the line
/// `chosen_header` when there is one, otherwise it is found by its content.
pub fn find_table(
    mut lines: Vec<StatementLine>,
    names: &ColumnNames,
    chosen_header: Option<u32>,
) -> Result<StatementTable, TableRefused> {
    let found = find_header(&lines, names)
        .ok_or(TableRefused::Unreadable(StatementUnreadable::TableNotFound));
    let header = match chosen_header {
        None => found?,
        Some(number) => {
            let chosen = candidates(&lines).find(|index| lines[*index].number == number);
            match chosen {
                Some(chosen) => chosen,
                None => return Err(found.err().unwrap_or(TableRefused::HeaderInvalid)),
            }
        }
    };
    let line_count = lines.len();

    // After the last line with two fields there are only sentences.
    let last = lines
        .iter()
        .rposition(|line| filled_fields(line) >= 2)
        .unwrap_or(header);
    lines.truncate(last + 1);
    let rows = lines.split_off(header + 1);
    if rows.is_empty() {
        return Err(TableRefused::Unreadable(StatementUnreadable::NoDataRow));
    }
    let header = &lines[header];
    let columns = name_columns(&header.fields);
    Ok(StatementTable {
        header: header.fields.clone(),
        header_row: header.number,
        proposed_mapping: propose_mapping(header, &columns, names),
        ignored_line_count: u32::try_from(line_count - rows.len() - 1).unwrap_or(u32::MAX),
        columns,
        rows,
    })
}

/// The mapping with its header on the first line that has every column of it,
/// wherever that is; nothing when no line has them all, or when that line has
/// two columns that could be one of them.
pub(super) fn fit_mapping(
    lines: &[StatementLine],
    mapping: &ColumnMapping,
) -> Option<ColumnMapping> {
    let header = candidates(lines).find(|index| {
        let names = name_columns(&lines[*index].fields);
        mapping
            .columns()
            .iter()
            .all(|column| names.iter().any(|name| name == column))
    })?;
    if not_remembered(&lines[header].fields, mapping).is_some() {
        return None;
    }
    Some(ColumnMapping {
        header_row: lines[header].number,
        ..mapping.clone()
    })
}

/// Why the mapping of a file with this header is not to be remembered, if it
/// is not: every mapped column needs a text of its own there, and one that is a
/// name.
pub(super) fn not_remembered(header: &[String], mapping: &ColumnMapping) -> Option<NotRemembered> {
    let names = name_columns(header);
    let texts: Vec<_> = header.iter().map(|text| normalize(text)).collect();
    let flaw = |column: &&str| {
        let index = names.iter().position(|name| name == column)?;
        let is_same = |text: &&String| **text == texts[index];
        if texts[index].is_empty() {
            Some(NotRemembered::WithoutName)
        } else if texts.iter().filter(is_same).count() > 1 {
            Some(NotRemembered::NameRepeated)
        } else if names[index] != header[index].trim() {
            // Cut: a text that long is no name.
            Some(NotRemembered::NameLikeData)
        } else {
            None
        }
    };
    let like_data = || (!mapping.has_only_real_names()).then_some(NotRemembered::NameLikeData);
    mapping.columns().iter().find_map(flaw).or_else(like_data)
}

/// The positions of the lines that could be the header. A line of account
/// data has one or two filled fields.
fn candidates(lines: &[StatementLine]) -> impl Iterator<Item = usize> + '_ {
    lines
        .iter()
        .take(LINES_SEARCHED)
        .enumerate()
        .filter(|(_, line)| filled_fields(line) >= MIN_HEADER_FIELDS)
        .map(|(index, _)| index)
}

fn find_header(lines: &[StatementLine], names: &ColumnNames) -> Option<usize> {
    candidates(lines)
        .find(|index| find_roles(&lines[*index].fields, names).is_some())
        .or_else(|| {
            candidates(lines).find(|index| {
                lines
                    .get(index + 1)
                    .is_some_and(|next| next.fields.len() == lines[*index].fields.len())
            })
        })
}

fn filled_fields(line: &StatementLine) -> usize {
    line.fields.iter().filter(|field| !field.is_empty()).count()
}

/// The positions of the date, the description and the amount.
fn find_roles(header: &[String], names: &ColumnNames) -> Option<[usize; 3]> {
    let texts: Vec<_> = header.iter().map(|text| comparable(text)).collect();
    let position = |known: &[String]| {
        known
            .iter()
            .find_map(|name| texts.iter().position(|text| text == name))
    };
    Some([
        position(&names.date)?,
        position(&names.description)?,
        position(&names.amount)?,
    ])
}

/// A header text as it is compared with the known names: normalized, without
/// a final `.` or `:` and without a final text in parentheses.
fn comparable(text: &str) -> String {
    let normalized = normalize(text);
    let mut rest = normalized.as_str();
    loop {
        let before = rest;
        rest = rest.strip_suffix(['.', ':']).unwrap_or(rest).trim_end();
        if rest.ends_with(')') {
            if let Some(start) = rest.rfind('(') {
                rest = rest[..start].trim_end();
            }
        }
        if rest == before {
            return rest.to_string();
        }
    }
}

fn propose_mapping(
    header: &StatementLine,
    columns: &[String],
    names: &ColumnNames,
) -> Option<ColumnMapping> {
    let [date, description, amount] = find_roles(&header.fields, names)?;
    Some(ColumnMapping {
        header_row: header.number,
        date_column: columns[date].clone(),
        description_column: columns[description].clone(),
        amount_column: columns[amount].clone(),
        positive_is_spending: None,
    })
}

/// A name for every column: its header text, or its position when it has
/// none; a number is added until it is unique.
fn name_columns(header: &[String]) -> Vec<String> {
    let mut taken = HashSet::new();
    let mut names = Vec::with_capacity(header.len());
    for (index, text) in header.iter().enumerate() {
        let text = match text.trim() {
            "" => format!("Coluna {}", index + 1),
            text => text.to_string(),
        };
        let mut name = cut(&text, MAX_COLUMN_NAME_LENGTH);
        let mut copy = 2;
        while taken.contains(&name) {
            let mark = format!(" ({copy})");
            name = cut(&text, MAX_COLUMN_NAME_LENGTH - mark.len()) + &mark;
            copy += 1;
        }
        taken.insert(name.clone());
        names.push(name);
    }
    names
}

fn cut(text: &str, length: usize) -> String {
    text.chars().take(length).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo";
    const ROW: &str = "05-03-2026;05-03-2026;LOJA;-1.00;Débito;10.00";

    fn names() -> ColumnNames {
        let list = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
        ColumnNames {
            date: list(&["data lancamento", "data de lancamento", "data mov", "data"]),
            description: list(&["descricao", "descritivo"]),
            amount: list(&["montante", "valor"]),
        }
    }

    /// The lines of a text as a reader gives them: numbered, without the
    /// empty ones.
    fn lines(texts: &[&str]) -> Vec<StatementLine> {
        (1..)
            .zip(texts)
            .map(|(number, text)| StatementLine {
                number,
                fields: text.split(';').map(|field| field.trim().into()).collect(),
            })
            .filter(|line| filled_fields(line) > 0)
            .collect()
    }

    fn find(texts: &[&str]) -> Result<StatementTable, TableRefused> {
        find_table(lines(texts), &names(), None)
    }

    fn numbers(table: &StatementTable) -> Vec<u32> {
        table.rows.iter().map(|row| row.number).collect()
    }

    fn proposal(table: &StatementTable) -> Option<[&str; 3]> {
        table.proposed_mapping.as_ref().map(|mapping| {
            assert_eq!(mapping.header_row, table.header_row);
            [
                mapping.date_column.as_str(),
                mapping.description_column.as_str(),
                mapping.amount_column.as_str(),
            ]
        })
    }

    #[test]
    fn a_header_on_the_first_line() {
        let table = find(&[HEADER, ROW, ROW]).ok().unwrap();
        assert_eq!(table.header_row, 1);
        assert_eq!(numbers(&table), [2, 3]);
        assert_eq!(table.ignored_line_count, 0);
        let columns = [
            "Data lançamento",
            "Data valor",
            "Descrição",
            "Montante",
            "Tipo",
            "Saldo",
        ];
        assert_eq!(table.columns, columns);
        assert_eq!(
            proposal(&table),
            Some(["Data lançamento", "Descrição", "Montante"])
        );
    }

    // S-001/AC-12, AC-14
    #[test]
    fn s001_ac12_a_header_on_line_13_below_the_account_data() {
        let table = find(&[
            "Banco Inventado",
            "Saldos e movimentos",
            "Conta ;00000000000",
            "Rede: ;000",
            "Moeda: ;EUR",
            "Saldo inicial: ;1.00",
            "Saldo final: ;2.00",
            "Saldo disponível: ;3.00",
            "Saldo autorizado: ;4.00",
            "Data de: ;01-01-2026",
            "Data até: ;31-03-2026",
            "",
            HEADER,
            ROW,
            ROW,
            "",
            "Uma frase no fim",
        ])
        .ok()
        .unwrap();
        assert_eq!(table.header_row, 13);
        assert_eq!(numbers(&table), [14, 15]);
        assert_eq!(table.ignored_line_count, 12);
    }

    // SP-003/TC-4
    #[test]
    fn sp003_tc4_a_header_on_line_11_with_the_names_of_the_card() {
        let mut texts = vec!["Cartão ;-"; 7];
        texts.extend(["", "", ""]);
        texts.push("Data de lançamento ;Data valor;Descrição;Rede;Montante");
        texts.push("05-03-2026;05-03-2026;LOJA;Visa;1.00");
        let table = find(&texts).ok().unwrap();
        assert_eq!(table.header_row, 11);
        assert_eq!(
            proposal(&table),
            Some(["Data de lançamento", "Descrição", "Montante"])
        );
    }

    // S-001/AC-13
    #[test]
    fn s001_ac13_names_are_compared_without_what_banks_add_to_them() {
        for header in [
            "Data mov.;Descritivo:;Valor (EUR)",
            "DATA:;DESCRIÇÃO ;Montante (EUR):",
            " data ; Descricao; montante. (€)",
        ] {
            let table = find(&[header, "a;b;c"]).ok().unwrap();
            let expected: Vec<_> = header.split(';').map(str::trim).collect();
            assert_eq!(proposal(&table).unwrap().to_vec(), expected);
        }
        assert_eq!(comparable("(EUR)"), "");
        assert_eq!(comparable("a)"), "a)");
    }

    #[test]
    fn the_order_of_the_known_names_decides_not_the_order_of_the_columns() {
        let table = find(&["Valor;Data;Montante;Data lançamento;Descrição", "a;b;c;d;e"])
            .ok()
            .unwrap();
        assert_eq!(
            proposal(&table),
            Some(["Data lançamento", "Descrição", "Montante"])
        );
    }

    #[test]
    fn the_value_date_is_never_proposed() {
        let table = find(&["Data valor;Descrição;Montante", "a;b;c"])
            .ok()
            .unwrap();
        assert_eq!(proposal(&table), None);
    }

    #[test]
    fn without_known_names_the_header_is_followed_by_a_line_as_long() {
        let table = find(&[
            "Conta ;1;EUR",
            "Saldo ;2",
            "Dia;Texto;Quantia;Outra",
            "05-03-2026;LOJA;1.00;",
        ])
        .ok()
        .unwrap();
        assert_eq!(table.header_row, 3);
        assert_eq!(numbers(&table), [4]);
        assert_eq!(table.ignored_line_count, 2);
        assert_eq!(proposal(&table), None);
    }

    #[test]
    fn known_names_win_over_an_earlier_line_that_looks_like_a_header() {
        let table = find(&["a;b;c", "d;e;f", HEADER, ROW]).ok().unwrap();
        assert_eq!(table.header_row, 3);
    }

    #[test]
    fn a_file_without_a_table_is_refused() {
        let unreadable = |texts: &[&str]| find(texts).err();
        let not_found = Some(TableRefused::Unreadable(StatementUnreadable::TableNotFound));
        assert_eq!(unreadable(&[]), not_found);
        assert_eq!(unreadable(&["one", "two;2"]), not_found);
        assert_eq!(unreadable(&["a;b;c", "d;e"]), not_found);
        let mut late = vec!["text;1"; 50];
        late.extend([HEADER, ROW]);
        assert_eq!(unreadable(&late), not_found);
        late.remove(0);
        assert_eq!(unreadable(&late), None, "the 50th line with content");

        let no_row = Some(TableRefused::Unreadable(StatementUnreadable::NoDataRow));
        assert_eq!(unreadable(&[HEADER]), no_row);
        assert_eq!(unreadable(&[HEADER, "", "Uma frase no fim"]), no_row);
    }

    // S-001/AC-7
    #[test]
    fn s001_ac7_only_sentences_after_the_last_row_are_outside_the_table() {
        let table = find(&[
            HEADER,
            ROW,
            "uma nota no meio",
            ROW,
            ";;Saldo final;10.00;;",
            "Uma frase",
            "",
            ";;outra frase",
        ])
        .ok()
        .unwrap();
        assert_eq!(numbers(&table), [2, 3, 4, 5]);
        assert_eq!(table.ignored_line_count, 2);
    }

    #[test]
    fn a_chosen_header_replaces_the_one_found() {
        let choose = |number| {
            let texts = ["Conta ;1", "Dia;Texto;Quantia", HEADER, ROW];
            find_table(lines(&texts), &names(), Some(number))
        };
        let table = choose(2).ok().unwrap();
        assert_eq!(table.columns, ["Dia", "Texto", "Quantia"]);
        assert_eq!(numbers(&table), [3, 4]);
        assert_eq!(table.ignored_line_count, 1);
        assert_eq!(proposal(&table), None);
        assert!(proposal(&choose(3).ok().unwrap()).is_some());
        // Account data, and a line that does not exist.
        assert_eq!(choose(1).err(), Some(TableRefused::HeaderInvalid));
        assert_eq!(choose(9).err(), Some(TableRefused::HeaderInvalid));
    }

    // SP-007, Behavior 2
    #[test]
    fn sp007_a_mapping_fits_the_first_line_with_all_its_columns() {
        let line_of = |texts: &[&str], columns: [&str; 3]| {
            let [date, description, amount] = columns.map(str::to_string);
            let mapping = ColumnMapping {
                header_row: 99,
                date_column: date,
                description_column: description,
                amount_column: amount,
                positive_is_spending: Some(true),
            };
            fit_mapping(&lines(texts), &mapping).map(|fit| {
                assert_eq!(fit.columns(), mapping.columns());
                assert_eq!(fit.positive_is_spending, Some(true));
                fit.header_row
            })
        };
        let known = ["Data lançamento", "Descrição", "Montante"];
        assert_eq!(line_of(&[HEADER, ROW], known), Some(1));
        let above = ["Conta ;1", "", "Dia;Descrição;Montante", HEADER, HEADER];
        assert_eq!(line_of(&above, known), Some(4));
        assert_eq!(line_of(&[ROW, ROW], known), None);
        assert_eq!(line_of(&[], known), None);
        // A column that could be another one fits nothing, and a later line
        // does not take its place.
        let odd = ["a;a;;b;c", "1;2;3;4;5"];
        assert_eq!(line_of(&odd, ["a", "b", "c"]), None);
        assert_eq!(line_of(&odd, ["a (2)", "b", "c"]), None);
        assert_eq!(line_of(&odd, ["Coluna 3", "b", "c"]), None);
        assert_eq!(line_of(&["a;b;c;C", "a;b;c;d"], ["a", "b", "c"]), None);
        assert_eq!(
            line_of(&["a;b;c;d;d", "1;2;3;4;5"], ["a", "b", "c"]),
            Some(1)
        );
        // As far as a header is looked for, and never among account data.
        let mut late = vec!["text;1"; 49];
        late.extend([HEADER, ROW]);
        assert_eq!(line_of(&late, known), Some(50));
        late.insert(0, "text;1");
        assert_eq!(line_of(&late, known), None);
        assert_eq!(line_of(&["a;b", "1;2"], ["a", "b", "Coluna 3"]), None);
    }

    // SP-007 after the review of cycle 07
    #[test]
    fn sp007_a_mapping_is_remembered_with_names_that_tell_the_columns_apart() {
        let long = "a".repeat(201);
        let header = ["Data", "Texto", "", "Valor", "valor ", "Nota 1", &long];
        let header: Vec<_> = header.iter().map(|text| text.to_string()).collect();
        let cut = "a".repeat(200);
        for (column, expected) in [
            ("Texto", None),
            ("Coluna 3", Some(NotRemembered::WithoutName)),
            ("Valor", Some(NotRemembered::NameRepeated)),
            ("valor", Some(NotRemembered::NameRepeated)),
            ("Nota 1", Some(NotRemembered::NameLikeData)),
            (cut.as_str(), Some(NotRemembered::NameLikeData)),
        ] {
            let mapping = ColumnMapping {
                header_row: 1,
                date_column: "Data".into(),
                description_column: "Data".into(),
                amount_column: column.into(),
                positive_is_spending: None,
            };
            assert_eq!(not_remembered(&header, &mapping), expected, "{column}");
        }
    }

    #[test]
    fn a_chosen_header_needs_nothing_else_to_look_like_one() {
        let texts = ["Dia;Texto;Quantia", "05-03-2026;LOJA;1.00;"];
        assert!(find(&texts).is_err());
        let table = find_table(lines(&texts), &names(), Some(1)).ok().unwrap();
        assert_eq!(numbers(&table), [2]);
    }

    #[test]
    fn every_column_has_a_name_of_its_own() {
        let name = |header: &[&str]| {
            let header: Vec<_> = header.iter().map(|text| text.to_string()).collect();
            name_columns(&header)
        };
        assert_eq!(
            name(&["Data", "", "Data", "Data (2)", "Data", ""]),
            [
                "Data",
                "Coluna 2",
                "Data (2)",
                "Data (2) (2)",
                "Data (3)",
                "Coluna 6"
            ]
        );
        assert_eq!(name(&["Coluna 2", ""]), ["Coluna 2", "Coluna 2 (2)"]);
        let long = "ã".repeat(300);
        let names = name(&[&long, &long]);
        assert_eq!(names[0], "ã".repeat(200));
        assert_eq!(names[1], format!("{} (2)", "ã".repeat(196)));
    }
}
