//! Finding the table and proposing the mapping (SP-003, Behavior 4). Works on
//! lines of text fields and knows nothing of a file format or of a bank.

use std::collections::HashSet;

use super::column_names::{AmountRole, ColumnNames};
use super::mapping::{AmountColumns, ColumnMapping, NotRemembered};
use super::row::looks_like_a_movement;
use super::statement::{StatementLine, StatementUnreadable};
use crate::shared::normalize;

/// The header is looked for among this many lines with content.
const LINES_SEARCHED: usize = 50;
const MIN_HEADER_FIELDS: usize = 3;
const MAX_COLUMN_NAME_LENGTH: usize = 200;
/// A field with this many digits may be an account number or a balance, and is
/// no name of a column.
const DIGITS_OF_DATA: usize = 4;
const MAX_CANDIDATES: usize = 20;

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
    /// When the names of the columns are known, and each is of one column.
    pub proposed_mapping: Option<ColumnMapping>,
    /// The lines that the person can choose as the header.
    pub candidates: Vec<HeaderCandidate>,
}

/// A line that could be the header, as it can be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderCandidate {
    pub number: u32,
    /// Without a digit: each is a `•`.
    pub cells: Vec<String>,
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
    let found = find_header(&lines, names).map_err(TableRefused::Unreadable);
    let header = match chosen_header {
        None => found?,
        Some(number) => {
            let chosen = searched(&lines).position(|line| line.number == number);
            let is_header = |index: &usize| {
                found == Ok(*index)
                    || has_known_names(&lines[*index], names)
                    || candidates(&lines).any(|candidate| candidate == *index)
            };
            match chosen.filter(is_header) {
                Some(chosen) => chosen,
                None => return Err(found.err().unwrap_or(TableRefused::HeaderInvalid)),
            }
        }
    };
    let candidates = candidates(&lines)
        .map(|index| masked(&lines[index]))
        .collect();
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
        candidates,
    })
}

/// The mapping with its header on the first line that has every column of it,
/// wherever that is, or on the line `chosen_header`; nothing when no line has
/// them all, or when that line has two columns that could be one of them.
pub(super) fn fit_mapping(
    lines: &[StatementLine],
    names: &ColumnNames,
    mapping: &ColumnMapping,
    chosen_header: Option<u32>,
) -> Option<ColumnMapping> {
    let header = searched(lines)
        .filter(|line| chosen_header.is_none_or(|number| line.number == number))
        .filter(|line| could_be_header(line) || has_known_names(line, names))
        .find(|line| {
            let columns = name_columns(&line.fields);
            let has = |column: &&str| columns.iter().any(|name| name == column);
            mapping.columns().iter().all(has)
        })?;
    let is_wrong = not_remembered(&header.fields, names, mapping).is_some()
        || reads_half_of_the_amounts(&header.fields, names, mapping);
    (!is_wrong).then(|| ColumnMapping {
        header_row: header.number,
        ..mapping.clone()
    })
}

/// Why the mapping of a file with this header is not to be remembered, if it
/// is not: every mapped column needs a text of its own there, and one that is a
/// name.
pub(super) fn not_remembered(
    header: &[String],
    known: &ColumnNames,
    mapping: &ColumnMapping,
) -> Option<NotRemembered> {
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
    let like_data = || (!mapping.has_only_real_names(known)).then_some(NotRemembered::NameLikeData);
    mapping.columns().iter().find_map(flaw).or_else(like_data)
}

/// Whether the one amount column of the mapping is a debit or a credit column,
/// and the header has both: spending would be money in, and the other half
/// would be left out (SP-005, Behavior 5).
pub(super) fn reads_half_of_the_amounts(
    header: &[String],
    names: &ColumnNames,
    mapping: &ColumnMapping,
) -> bool {
    let AmountColumns::Signed(amount) = &mapping.amount else {
        return false;
    };
    let columns = name_columns(header);
    let is_mapped = |index: usize| columns[index] == *amount;
    let of = |is_one: &dyn Fn(&str) -> bool| -> Vec<usize> {
        (0..header.len())
            .filter(|index| is_one(&header[*index]))
            .collect()
    };
    let debits = of(&|text| names.is_debit(text));
    let credits = of(&|text| names.is_credit(text));
    let has_both = !debits.is_empty() && !credits.is_empty();
    has_both && debits.into_iter().chain(credits).any(is_mapped)
}

/// The lines among which the header is looked for.
fn searched(lines: &[StatementLine]) -> impl Iterator<Item = &StatementLine> {
    lines.iter().take(LINES_SEARCHED)
}

/// The positions of the lines that the person can choose as the header.
fn candidates(lines: &[StatementLine]) -> impl Iterator<Item = usize> + '_ {
    searched(lines)
        .enumerate()
        .filter(|(_, line)| could_be_header(line))
        .map(|(index, _)| index)
        .take(MAX_CANDIDATES)
}

/// Neither a line of account data, which has one or two filled fields or a field
/// with many digits, nor a movement, whose date has eight.
fn could_be_header(line: &StatementLine) -> bool {
    let is_data =
        |field: &String| field.chars().filter(|one| one.is_numeric()).count() >= DIGITS_OF_DATA;
    filled_fields(line) >= MIN_HEADER_FIELDS && !line.fields.iter().any(is_data)
}

fn is_movement(line: &StatementLine) -> bool {
    filled_fields(line) >= MIN_HEADER_FIELDS && looks_like_a_movement(line)
}

fn has_known_names(line: &StatementLine, names: &ColumnNames) -> bool {
    filled_fields(line) >= MIN_HEADER_FIELDS && names.roles(&line.fields).is_some()
}

fn masked(line: &StatementLine) -> HeaderCandidate {
    let mask = |one: char| if one.is_numeric() { '•' } else { one };
    HeaderCandidate {
        number: line.number,
        cells: line
            .fields
            .iter()
            .map(|field| field.chars().map(mask).collect())
            .collect(),
    }
}

/// The first line with known names; without one, the line right above the
/// first movement. A file without a header is refused: otherwise its first
/// movement would be taken for it, and lost.
pub(super) fn find_header(
    lines: &[StatementLine],
    names: &ColumnNames,
) -> Result<usize, StatementUnreadable> {
    if let Some(known) = searched(lines).position(|line| has_known_names(line, names)) {
        return Ok(known);
    }
    let movement = searched(lines)
        .position(is_movement)
        .ok_or(StatementUnreadable::TableNotFound)?;
    movement
        .checked_sub(1)
        .filter(|above| could_be_header(&lines[*above]))
        .ok_or(StatementUnreadable::HeaderMissing)
}

/// Whether the names of the header at `index` tell what every column is.
pub(super) fn is_header_known(lines: &[StatementLine], index: usize, names: &ColumnNames) -> bool {
    has_known_names(&lines[index], names)
}

fn filled_fields(line: &StatementLine) -> usize {
    line.fields.iter().filter(|field| !field.is_empty()).count()
}

/// Nothing when a name is missing, or is of two columns.
fn propose_mapping(
    header: &StatementLine,
    columns: &[String],
    names: &ColumnNames,
) -> Option<ColumnMapping> {
    let roles = names.roles(&header.fields)?;
    let name = |index: usize| columns[index].clone();
    Some(ColumnMapping {
        header_row: header.number,
        date_column: name(roles.date?),
        description_column: name(roles.description?),
        amount: match roles.amount {
            AmountRole::Signed(amount) => AmountColumns::Signed(name(amount?)),
            AmountRole::DebitCredit(debit, credit) => AmountColumns::DebitCredit {
                debit: name(debit?),
                credit: name(credit?),
            },
        },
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
            debit: list(&["debito"]),
            credit: list(&["credito"]),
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
                numbers: Vec::new(),
                separator: Some(';'),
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
                signed(mapping),
            ]
        })
    }

    fn signed(mapping: &ColumnMapping) -> &str {
        match &mapping.amount {
            AmountColumns::Signed(amount) => amount,
            AmountColumns::DebitCredit { .. } => panic!("one amount column"),
        }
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
        let table = find(&["Data valor;Descrição;Montante", "05-03-2026;b;1.00"])
            .ok()
            .unwrap();
        assert_eq!(proposal(&table), None);
    }

    #[test]
    fn without_known_names_the_header_is_right_above_the_first_movement() {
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
                amount: AmountColumns::Signed(amount),
                positive_is_spending: Some(true),
            };
            fit_mapping(&lines(texts), &names(), &mapping, None).map(|fit| {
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
        let odd = ["a;a;;b;Valor", "1;2;3;4;5"];
        assert_eq!(line_of(&odd, ["a", "b", "Valor"]), None);
        assert_eq!(line_of(&odd, ["a (2)", "b", "Valor"]), None);
        assert_eq!(line_of(&odd, ["Coluna 3", "b", "Valor"]), None);
        let twice = ["a;b;Valor;VALOR", "a;b;Valor;d"];
        assert_eq!(line_of(&twice, ["a", "b", "Valor"]), None);
        assert_eq!(
            line_of(&["a;b;Valor;d;d", "1;2;3;4;5"], ["a", "b", "Valor"]),
            Some(1)
        );
        // SP-005, Behavior 5b: no name is known.
        assert_eq!(line_of(&["a;b;c", "1;2;3"], ["a", "b", "c"]), None);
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
                amount: AmountColumns::Signed(column.into()),
                positive_is_spending: None,
            };
            assert_eq!(
                not_remembered(&header, &names(), &mapping),
                expected,
                "{column}"
            );
        }
    }

    #[test]
    fn a_chosen_header_needs_nothing_else_to_look_like_one() {
        let texts = ["Dia;Texto;Quantia", "ontem;LOJA;1.00;"];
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

    // SP-005/TC-4 (reading)
    #[test]
    fn sp005_tc4_a_file_without_a_header_is_refused_and_loses_no_movement() {
        let movements = ["05-03-2026;CAFE;-1,20", "06-03-2026;CAFE;-1,20"];
        let missing = Some(TableRefused::Unreadable(StatementUnreadable::HeaderMissing));
        assert_eq!(find(&movements).err(), missing);
        let with = |above: &str| find(&[above, movements[0], movements[1]]);
        assert_eq!(numbers(&with("Quando;O quê;Quanto").ok().unwrap()), [2, 3]);
        // Neither a title nor a line of account data.
        for above in ["Movimentos", "Conta;EUR", "Conta;0000MARCA;EUR", "a;b;1234"] {
            assert_eq!(with(above).err(), missing, "{above}");
        }
        assert_eq!(with("a;b;123").ok().unwrap().header_row, 1);
        // A line in between is the one right above.
        let table = find(&["Quando;O quê;Quanto", "", "Titular;;EUR", movements[0]]);
        assert_eq!(table.err(), missing);
        // Without a movement there is no table to speak of.
        let not_found = Some(TableRefused::Unreadable(StatementUnreadable::TableNotFound));
        assert_eq!(find(&["Quando;O quê;Quanto", "a;b;c"]).err(), not_found);
    }

    // SP-005/TC-5 (reading)
    #[test]
    fn sp005_tc5_a_line_of_account_data_is_never_the_header_nor_shown() {
        let above = ["EXTRATO;00000000000;EUR;;", "Conta;0000MARCA;EUR;;"];
        let rows = [
            "Dia;Nota;Texto;Quantia;Resto",
            "05-03-2026;x;LOJA;-1,00;9,00",
        ];
        let table = find(&[above[0], above[1], rows[0], rows[1]]).ok().unwrap();
        assert_eq!(table.header_row, 3);
        let numbers: Vec<_> = table.candidates.iter().map(|one| one.number).collect();
        assert_eq!(numbers, [3]);
        for chosen in [1, 2, 4] {
            let texts = [above[0], above[1], rows[0], rows[1]];
            let found = find_table(lines(&texts), &names(), Some(chosen));
            assert_eq!(found.err(), Some(TableRefused::HeaderInvalid), "{chosen}");
        }
        let missing = Some(TableRefused::Unreadable(StatementUnreadable::HeaderMissing));
        assert_eq!(find(&[above[0], above[1], rows[1]]).err(), missing);
    }

    // SP-005/TC-6
    #[test]
    fn sp005_tc6_a_header_is_found_and_nothing_proposed_when_a_role_has_two_columns() {
        let two = ["a;b;c", "Data;Descrição;Montante (USD);Montante (EUR)", ROW];
        let table = find(&two).ok().unwrap();
        assert_eq!(table.header_row, 2);
        assert_eq!(proposal(&table), None);
        let table = find(&["Data (valor);Data (lançamento);Descrição;Montante", ROW]);
        let columns = Some(["Data (lançamento)", "Descrição", "Montante"]);
        assert_eq!(proposal(&table.ok().unwrap()), columns);
    }

    // S-002/AC-2 (reading)
    #[test]
    fn s002_ac2_the_lines_to_choose_from_have_no_digit_and_no_movement() {
        let texts = [
            "Banco Inventado",
            "Titular;NOME INVENTADO",
            "Conta;00000000000;EUR",
            "Ano 26;Linha٣;x",
            HEADER,
            ROW,
            "05-03-2026;LOJA;1.00",
        ];
        let table = find(&texts).ok().unwrap();
        let cells = |texts: &[&str]| texts.iter().map(|text| text.to_string()).collect();
        let expected = [
            HeaderCandidate {
                number: 4,
                cells: cells(&["Ano ••", "Linha•", "x"]),
            },
            HeaderCandidate {
                number: 5,
                cells: cells(&HEADER.split(';').collect::<Vec<_>>()),
            },
        ];
        assert_eq!(table.candidates, expected);
        let mut many = vec!["a;b;c"; 30];
        many.push(ROW);
        assert_eq!(find(&many).ok().unwrap().candidates.len(), 20);
    }

    // A header with known names may have digits in a column nobody maps: it is
    // not shown among the lines, and is accepted when the mapping has it.
    #[test]
    fn a_header_with_known_names_can_be_chosen_whatever_else_it_has() {
        let texts = ["Data;Descrição;Montante;Saldo em 31-12-2025", ROW];
        let table = find(&texts).ok().unwrap();
        assert!(table.candidates.is_empty());
        assert!(proposal(&table).is_some());
        assert!(find_table(lines(&texts), &names(), Some(1)).is_ok());
        let mapping = table.proposed_mapping.unwrap();
        let fit = fit_mapping(&lines(&texts), &names(), &mapping, None);
        assert_eq!(fit.map(|fit| fit.header_row), Some(1));
    }

    // SP-005/TC-7 (reading)
    #[test]
    fn sp005_tc7_one_of_two_columns_of_amounts_is_half_of_them() {
        let is_half = |header: &str, amount: &str| {
            let header: Vec<_> = header.split(';').map(str::to_string).collect();
            let mapping = ColumnMapping {
                header_row: 1,
                date_column: "Data".into(),
                description_column: "Descrição".into(),
                amount: AmountColumns::Signed(amount.into()),
                positive_is_spending: None,
            };
            reads_half_of_the_amounts(&header, &names(), &mapping)
        };
        let both = "Data;Descrição;Débito;Crédito;Saldo";
        assert!(is_half(both, "Débito") && is_half(both, "Crédito"));
        assert!(!is_half(both, "Saldo"));
        assert!(!is_half("Data;Descrição;Débito;Outro", "Débito"));
        assert!(is_half("Quando;O quê;Débito;Crédito", "Débito"));
        assert!(is_half("Data;Descrição;Montante;Débito;Crédito", "Débito"));
    }
}
