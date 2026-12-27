//! Reading the rows of the table: date, amount and description (SP-003,
//! Behavior 6).

use std::collections::HashMap;

use time::{Date, Duration, Month};

use super::cut_values::in_doubt;
use super::statement::StatementLine;
use crate::shared::Money;

/// Thousands separators not counted. With 9, no number of rows that can be
/// imported overflows a sum of cents (SP-015, Behavior 7).
const MAX_INTEGER_DIGITS: usize = 9;

/// The first year of the movements that are read. An earlier date is a mistake
/// of the file or of who made it.
const FIRST_YEAR: i32 = 1990;

/// Why a row is not imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectReason {
    /// Or it is a date that no statement has: see `is_plausible`.
    DateUnreadable,
    AmountUnreadable,
    DescriptionMissing,
    /// Money out and money in in the same row.
    DebitAndCreditBothFilled,
}

/// A row that was read.
#[derive(Clone, PartialEq, Eq)]
pub struct StatementRow {
    /// Its line number in the file.
    pub number: u32,
    pub movement_date: Date,
    pub description: String,
    pub amount: Money,
}

impl StatementRow {
    pub(super) fn inverted(&self) -> Self {
        StatementRow {
            amount: self.amount.inverted(),
            ..self.clone()
        }
    }
}

/// Where the mapped columns are in a line, and how many columns the header has.
#[derive(Debug, Clone, Copy)]
pub(super) struct ColumnPositions {
    pub date: usize,
    pub description: usize,
    pub amount: AmountPositions,
    pub count: usize,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum AmountPositions {
    Signed(usize),
    DebitCredit { debit: usize, credit: usize },
}

impl AmountPositions {
    fn all(self) -> impl Iterator<Item = usize> {
        let (first, second) = match self {
            AmountPositions::Signed(amount) => (amount, None),
            AmountPositions::DebitCredit { debit, credit } => (debit, Some(credit)),
        };
        std::iter::once(first).chain(second)
    }
}

/// Reads every row, with one decimal convention for the whole file. `today`
/// tells the dates that are too far ahead.
pub(super) fn read_rows(
    lines: &[StatementLine],
    positions: ColumnPositions,
    today: Date,
) -> Vec<Result<StatementRow, RejectReason>> {
    let width = usual_width(lines, positions.count);
    let has_moved = |line: &StatementLine| has_moved_columns(line, positions.count, width);
    // In a row whose columns moved, that cell is not an amount. A cell that is
    // a number says nothing of how the texts are written.
    let amounts = lines
        .iter()
        .filter(|line| !has_moved(line))
        .flat_map(|line| positions.amount.all().map(move |position| (line, position)))
        .filter(|(line, position)| !line.numbers.contains(position))
        .map(|(line, position)| field(line, position));
    let decimal_mark = DecimalMark::of(amounts);
    let in_their_place: Vec<_> = lines
        .iter()
        .map(|line| (!has_moved(line)).then_some(line))
        .collect();
    let columns: Vec<_> = positions.amount.all().collect();
    let in_doubt = in_doubt(&in_their_place, &columns);
    in_their_place
        .into_iter()
        .zip(in_doubt)
        .map(|(line, is_in_doubt)| match line {
            Some(line) if !is_in_doubt => read_row(line, positions, decimal_mark, today),
            _ => Err(RejectReason::AmountUnreadable),
        })
        .collect()
}

fn read_row(
    line: &StatementLine,
    positions: ColumnPositions,
    decimal_mark: DecimalMark,
    today: Date,
) -> Result<StatementRow, RejectReason> {
    Ok(StatementRow {
        number: line.number,
        movement_date: parse_date(field(line, positions.date))
            .filter(|date| is_plausible(*date, today))
            .ok_or(RejectReason::DateUnreadable)?,
        amount: match positions.amount {
            AmountPositions::Signed(position) => {
                read_amount(line, position, decimal_mark).ok_or(RejectReason::AmountUnreadable)?
            }
            AmountPositions::DebitCredit { debit, credit } => {
                read_debit_or_credit(line, debit, credit, decimal_mark)?
            }
        },
        description: clean_description(field(line, positions.description))
            .ok_or(RejectReason::DescriptionMissing)?,
    })
}

/// Whether the line has a date and, in another field, an amount in either
/// decimal convention.
pub(super) fn looks_like_a_movement(line: &StatementLine) -> bool {
    let is_date = |index: &usize| parse_date(&line.fields[*index]).is_some();
    let is_amount = |index: usize| match line.numbers.contains(&index) {
        true => parse_number(&line.fields[index]).is_some(),
        false => is_number(&line.fields[index]),
    };
    let date = (0..line.fields.len()).find(is_date);
    // The text of a date is never an amount.
    date.is_some() && (0..line.fields.len()).any(is_amount)
}

/// A field that is missing at the end of a line is empty.
fn field(line: &StatementLine, position: usize) -> &str {
    line.fields.get(position).map_or("", String::as_str)
}

/// How many fields a line of the table has: as many as the header or, when most
/// rows end with more separators than it does, as those rows.
fn usual_width(lines: &[StatementLine], column_count: usize) -> usize {
    let mut rows_of = HashMap::new();
    for line in lines {
        *rows_of.entry(line.fields.len()).or_insert(0_usize) += 1;
    }
    let most_common = rows_of
        .into_iter()
        // Of two as common, the smaller.
        .max_by_key(|(width, rows)| (*rows, std::cmp::Reverse(*width)))
        .map_or(0, |(width, _)| width);
    most_common.max(column_count)
}

/// A separator inside a text moved the columns of this row: there is text beyond
/// the last column of the header, or one field more than usual, empty or not.
fn has_moved_columns(line: &StatementLine, column_count: usize, usual_width: usize) -> bool {
    line.fields.len() > usual_width
        || line
            .fields
            .iter()
            .skip(column_count)
            .any(|field| !field.is_empty())
}

/// `dd-mm-yyyy`, `dd/mm/yyyy` or `yyyy-mm-dd`, and a day that exists.
fn parse_date(text: &str) -> Option<Date> {
    let separator = if text.contains('/') { '/' } else { '-' };
    let mut parts = text.split(separator);
    let (first, month, last) = (parts.next()?, parts.next()?, parts.next()?);
    let is_year_first = separator == '-' && first.len() == 4;
    let (day, year) = if is_year_first {
        (last, first)
    } else {
        (first, last)
    };
    if parts.next().is_some() || day.len() != 2 || month.len() != 2 || year.len() != 4 {
        return None;
    }
    if ![day, month, year].into_iter().all(only_digits) {
        return None;
    }
    let month = Month::try_from(month.parse::<u8>().ok()?).ok()?;
    Date::from_calendar_date(year.parse().ok()?, month, day.parse().ok()?).ok()
}

/// From 1990 to one year after today. One date far away would hide the real
/// months in every report.
fn is_plausible(date: Date, today: Date) -> bool {
    let in_a_year = today
        .replace_year(today.year() + 1)
        // From 29 February to 1 March.
        .unwrap_or_else(|_| today.saturating_add(Duration::days(366)));
    date.year() >= FIRST_YEAR && date <= in_a_year
}

/// What separates the cents. Decided once for the file, because one value
/// alone may not tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecimalMark {
    /// Points separate the thousands.
    Comma,
    /// Nothing separates the thousands.
    Point,
    /// Commas separate the thousands.
    PointAfterCommas,
    /// The column has a comma for the cents in one value and for the thousands
    /// in another. Only a value that can be read in one way is read.
    CommaInDoubt,
}

impl DecimalMark {
    /// A comma when any number of the amount column has one, unless some value
    /// proves that commas separate the thousands: `1,234.56` or `1,234,567`, and
    /// never `1,234`. Then every value has to agree.
    fn of<'a>(amounts: impl Iterator<Item = &'a str>) -> Self {
        let (mut has_comma, mut has_proof, mut has_other) = (false, false, false);
        for text in amounts {
            let (_, digits) = split_sign(&without_spaces(text));
            let is_number = |one: char| one.is_ascii_digit() || ".,".contains(one);
            if digits.is_empty() || !digits.chars().all(is_number) {
                continue;
            }
            has_comma |= digits.contains(',');
            match has_commas_for_thousands(&digits) {
                Some(is_proof) => has_proof |= is_proof,
                None => has_other = true,
            }
        }
        match (has_comma, has_proof, has_other) {
            (false, ..) => DecimalMark::Point,
            (true, false, _) => DecimalMark::Comma,
            (true, true, false) => DecimalMark::PointAfterCommas,
            (true, true, true) => DecimalMark::CommaInDoubt,
        }
    }
}

/// Whether the number is well written with points for the cents and commas, if
/// any, for the thousands; and then whether it can be nothing else.
fn has_commas_for_thousands(digits: &str) -> Option<bool> {
    let (integer, decimals) = match digits.split_once('.') {
        Some((integer, decimals)) => (integer, Some(decimals)),
        None => (digits, None),
    };
    if decimals.is_some_and(|text| !only_digits(text) || text.len() > 2) {
        return None;
    }
    join_thousands(integer, ',').filter(|joined| only_digits(joined))?;
    let commas = integer.matches(',').count();
    Some(commas > 1 || (commas == 1 && decimals.is_some()))
}

/// Whether the text is an amount in any of the conventions.
pub(super) fn is_number(text: &str) -> bool {
    [
        DecimalMark::Comma,
        DecimalMark::Point,
        DecimalMark::PointAfterCommas,
    ]
    .into_iter()
    .any(|mark| parse_amount(text, mark).is_some())
}

/// Whether it is an amount and cannot be only a number of something: it has a
/// sign, or cents.
pub(super) fn is_signed_or_with_cents(text: &str) -> bool {
    let bare = without_spaces(text);
    let has_sign = bare.starts_with(['-', '+']);
    let cents = bare.rsplit_once(['.', ',']).map(|(_, cents)| cents.len());
    is_number(text) && (has_sign || cents.is_some_and(|length| length < 3))
}

fn read_amount(line: &StatementLine, position: usize, mark: DecimalMark) -> Option<Money> {
    let text = field(line, position);
    if line.numbers.contains(&position) {
        parse_number(text)
    } else {
        parse_amount(text, mark)
    }
}

/// The amount of a row with money out in one column and money in in the other. A
/// zero is as good as nothing.
fn read_debit_or_credit(
    line: &StatementLine,
    debit: usize,
    credit: usize,
    mark: DecimalMark,
) -> Result<Money, RejectReason> {
    let read = |position| match field(line, position) {
        "" => Ok(None),
        _ => read_amount(line, position, mark)
            .map(|amount| Some(amount.cents()).filter(|cents| *cents != 0))
            .ok_or(RejectReason::AmountUnreadable),
    };
    match (read(debit)?, read(credit)?) {
        (Some(_), Some(_)) => Err(RejectReason::DebitAndCreditBothFilled),
        // Banks write what is out as a positive number or as a negative one.
        (Some(cents), None) => Ok(Money::from_cents(-cents.abs())),
        // Nothing says what a negative number is among the money in: perhaps it
        // was taken back. The person sees the row, instead of a guess.
        (None, Some(cents)) if cents > 0 => Ok(Money::from_cents(cents)),
        _ => Err(RejectReason::AmountUnreadable),
    }
}

/// The number of a cell of a spreadsheet, which is not stored in cents and may
/// be a hair away from them: up to 0.000001 it is that number of cents.
fn parse_number(text: &str) -> Option<Money> {
    let (number, beyond) = match text.split_once('.') {
        Some((_, decimals)) if decimals.len() > 2 && only_digits(decimals) => {
            text.split_at(text.len() - decimals.len() + 2)
        }
        _ => (text, ""),
    };
    let cents = parse_amount(number, DecimalMark::Point)?.cents();
    // Of a cent, in parts of ten thousand: 1 is 0.000001.
    let is_below = beyond.starts_with("0000")
        || (beyond.starts_with("0001") && beyond[4..].bytes().all(|digit| digit == b'0'));
    let away = if text.starts_with('-') { -1 } else { 1 };
    if beyond.is_empty() || beyond.bytes().all(|digit| digit == b'0') || is_below {
        Some(Money::from_cents(cents))
    } else if beyond.starts_with("9999") {
        Some(Money::from_cents(cents + away))
    } else {
        None
    }
}

/// From text to whole cents, without a floating-point number on the way.
fn parse_amount(text: &str, decimal_mark: DecimalMark) -> Option<Money> {
    let (negative, digits) = split_sign(&without_spaces(text));
    let is_in_doubt = digits.contains('.') && !digits.contains(',');
    if decimal_mark == DecimalMark::CommaInDoubt && is_in_doubt {
        return None;
    }
    let mark = match decimal_mark {
        DecimalMark::Comma | DecimalMark::CommaInDoubt => ',',
        DecimalMark::Point | DecimalMark::PointAfterCommas => '.',
    };
    let (integer, decimals) = match digits.split_once(mark) {
        Some((integer, decimals)) => (integer, Some(decimals)),
        None => (digits.as_str(), None),
    };
    let integer = match decimal_mark {
        DecimalMark::Comma | DecimalMark::CommaInDoubt => join_thousands(integer, '.')?,
        DecimalMark::PointAfterCommas => join_thousands(integer, ',')?,
        DecimalMark::Point => integer.to_string(),
    };
    if !only_digits(&integer) || integer.len() > MAX_INTEGER_DIGITS {
        return None;
    }
    let decimals = match decimals {
        None => 0,
        Some(text) if !only_digits(text) => return None,
        Some(text) if text.len() == 1 => text.parse::<i64>().ok()? * 10,
        Some(text) if text.len() == 2 => text.parse::<i64>().ok()?,
        Some(_) => return None,
    };
    let cents = integer.parse::<i64>().ok()? * 100 + decimals;
    Some(Money::from_cents(if negative { -cents } else { cents }))
}

/// Without the euro sign and the spaces, no-break spaces included.
pub(super) fn without_spaces(text: &str) -> String {
    text.chars()
        .filter(|character| *character != '€' && !character.is_whitespace())
        .collect()
}

/// Whether the amount is negative, and the amount without its sign.
pub(super) fn split_sign(text: &str) -> (bool, String) {
    match text.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, text.strip_prefix('+').unwrap_or(text).to_string()),
    }
}

/// `1.234.567` without its separators, which must separate groups of three.
fn join_thousands(text: &str, separator: char) -> Option<String> {
    let mut groups = text.split(separator);
    let first = groups.next()?;
    let mut others = groups.peekable();
    if others.peek().is_some() && !(1..=3).contains(&first.len()) {
        return None;
    }
    let mut joined = first.to_string();
    for group in others {
        if group.len() != 3 {
            return None;
        }
        joined.push_str(group);
    }
    Some(joined)
}

fn only_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// The text without spaces around it and with every run of white space as one
/// space; nothing when that leaves nothing.
fn clean_description(text: &str) -> Option<String> {
    let words: Vec<_> = text.split_whitespace().collect();
    (!words.is_empty()).then(|| words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(number: u32, fields: &[&str]) -> StatementLine {
        StatementLine {
            number,
            fields: fields.iter().map(|field| field.to_string()).collect(),
            numbers: Vec::new(),
            separator: Some(';'),
        }
    }

    fn positions() -> ColumnPositions {
        ColumnPositions {
            date: 0,
            description: 1,
            amount: AmountPositions::Signed(2),
            count: 4,
        }
    }

    fn today() -> Date {
        Date::from_calendar_date(2026, Month::December, 27).unwrap()
    }

    /// Reads rows of the columns date, description, amount and one more.
    fn read(rows: &[&[&str]]) -> Vec<Result<(String, String, i64), RejectReason>> {
        let lines: Vec<_> = rows.iter().map(|fields| line(7, fields)).collect();
        read_rows(&lines, positions(), today())
            .into_iter()
            .map(|row| {
                row.map(|row| {
                    assert_eq!(row.number, 7);
                    let date = row.movement_date.to_string();
                    (date, row.description, row.amount.cents())
                })
            })
            .collect()
    }

    // S-001/AC-3
    #[test]
    fn s001_ac3_dates_are_read_with_both_separators() {
        let date = |day, month, year| Date::from_calendar_date(year, month, day).ok();
        for (text, expected) in [
            ("05-03-2026", date(5, Month::March, 2026)),
            ("05/03/2026", date(5, Month::March, 2026)),
            ("29-02-2024", date(29, Month::February, 2024)),
            ("31/12/1999", date(31, Month::December, 1999)),
            // S-002/AC-8
            ("2026-03-05", date(5, Month::March, 2026)),
            ("2024-02-29", date(29, Month::February, 2024)),
        ] {
            assert!(expected.is_some());
            assert_eq!(parse_date(text), expected, "{text}");
        }
    }

    // Security of cycle 08, C22
    #[test]
    fn c22_a_date_is_from_1990_to_one_year_after_today() {
        let date = |text: &str| parse_date(text).unwrap();
        for (today, text, expected) in [
            ("27-12-2026", "01-01-0001", false),
            ("27-12-2026", "31-12-1989", false),
            ("27-12-2026", "01-01-1990", true),
            ("27-12-2026", "27-12-2026", true),
            ("27-12-2026", "27-12-2027", true),
            ("27-12-2026", "28-12-2027", false),
            ("27-12-2026", "31-12-9999", false),
            ("29-02-2028", "01-03-2029", true),
            ("29-02-2028", "02-03-2029", false),
        ] {
            let found = is_plausible(date(text), date(today));
            assert_eq!(found, expected, "{text}, on {today}");
        }
        let rows = read(&[&["31-12-1989", "LOJA", "1.00", ""]]);
        assert_eq!(rows, [Err(RejectReason::DateUnreadable)]);
    }

    #[test]
    fn what_is_not_a_date_is_refused() {
        for text in [
            "",
            "29-02-2026",
            "31-04-2026",
            "00-01-2026",
            "01-00-2026",
            "01-13-2026",
            "5-3-2026",
            "05-03-26",
            "2026/03/05",
            "2026-13-05",
            "2026-02-29",
            "2026-3-5",
            "2026-05-03-01",
            "2026-05-2026",
            "05-03/2026",
            "05.03.2026",
            "05 03 2026",
            "+5-03-2026",
            "05-03-2026 10:00",
            "05-03-2026-",
            "Saldo final",
            "０５-03-2026",
        ] {
            assert_eq!(parse_date(text), None, "{text:?}");
        }
    }

    // S-001/AC-3
    #[test]
    fn s001_ac3_amounts_with_a_decimal_comma() {
        for (text, cents) in [
            ("-1.234,56", -123_456),
            ("1.234.567,89", 123_456_789),
            ("1234,56", 123_456),
            ("45,1", 4_510),
            ("1500", 150_000),
            ("1.500", 150_000),
            ("+0,05", 5),
            ("0,00", 0),
            ("-0,01", -1),
            ("- 1 234,56 €", -123_456),
            ("1\u{a0}234,56\u{202f}€", 123_456),
            ("€10,00", 1_000),
            ("-999.999.999,99", -99_999_999_999),
            ("999 999 999", 99_999_999_900),
        ] {
            let read = parse_amount(text, DecimalMark::Comma);
            assert_eq!(read, Some(Money::from_cents(cents)), "{text:?}");
        }
        for text in [
            "",
            "-",
            "+",
            "€",
            ",",
            ",50",
            "45,",
            "12.34",
            "1.2345",
            "1234.567",
            ".500",
            "1..500",
            "1.500.",
            "1,234",
            "1,2,3",
            "--1",
            "+-1",
            "1-",
            "1e3",
            "abc",
            "10 EUR",
            "−5,00",
            "1000000000",
            "-1.000.000.000,00",
            "١,00",
        ] {
            assert_eq!(parse_amount(text, DecimalMark::Comma), None, "{text:?}");
        }
    }

    // S-001/AC-12 (reading)
    #[test]
    fn s001_ac12_amounts_with_a_decimal_point() {
        for (text, cents) in [
            ("-1234.56", -123_456),
            ("45.1", 4_510),
            ("1500", 150_000),
            ("0.00", 0),
            ("+7.00 €", 700),
            ("999 999 999.99", 99_999_999_999),
        ] {
            let read = parse_amount(text, DecimalMark::Point);
            assert_eq!(read, Some(Money::from_cents(cents)), "{text:?}");
        }
        for text in ["", "1.500", "1.234.56", "1,5", ".5", "5.", "1000000000.00"] {
            assert_eq!(parse_amount(text, DecimalMark::Point), None, "{text:?}");
        }
    }

    // SP-005, Behavior 3
    #[test]
    fn sp005_the_number_of_a_cell_becomes_cents() {
        for (text, cents) in [
            ("-12.34", Some(-1_234)),
            ("1500", Some(150_000)),
            ("1234.5", Some(123_450)),
            ("0", Some(0)),
            ("-0", Some(0)),
            // A hair away from the cents, on either side.
            ("12.340000000000002", Some(1_234)),
            ("-12.340000000000002", Some(-1_234)),
            ("12.339999999999998", Some(1_234)),
            ("-12.339999999999998", Some(-1_234)),
            ("0.9999999999", Some(100)),
            ("-0.0000000001", Some(0)),
            ("12.340001", Some(1_234)),
            ("12.339999", Some(1_234)),
            // Farther than that.
            ("12.3400011", None),
            ("12.3399989", None),
            ("12.345", None),
            ("1.234", None),
            ("1000000000", None),
            ("NaN", None),
            ("inf", None),
            ("", None),
        ] {
            assert_eq!(parse_number(text).map(Money::cents), cents, "{text}");
        }
    }

    // A comma in one text does not turn 12.345 into twelve thousand.
    #[test]
    fn sp005_numbers_and_texts_in_one_column_are_each_read_as_they_are() {
        let amounts = |cells: &[(&str, bool)]| -> Vec<_> {
            let lines: Vec<_> = cells
                .iter()
                .map(|(text, is_number)| StatementLine {
                    numbers: if *is_number { vec![2] } else { Vec::new() },
                    ..line(7, &["05-03-2026", "LOJA", text])
                })
                .collect();
            read_rows(&lines, positions(), today())
                .into_iter()
                .map(|row| row.ok().map(|row| row.amount.cents()))
                .collect()
        };
        let cells = [
            ("12.34", true),
            ("12.345", true),
            ("1.234,56", false),
            ("1.500", false),
        ];
        assert_eq!(
            amounts(&cells),
            [Some(1_234), None, Some(123_456), Some(150_000)]
        );
        // The text alone would be read with a decimal point.
        assert_eq!(
            amounts(&[("1.5", true), ("2.50", false)]),
            [Some(150), Some(250)]
        );
    }

    #[test]
    fn one_number_with_a_comma_decides_for_the_file() {
        let of = |values: &[&str]| DecimalMark::of(values.iter().copied());
        assert_eq!(of(&["1.500", "-3,00 €"]), DecimalMark::Comma);
        assert_eq!(of(&["1.500", "12.34"]), DecimalMark::Point);
        // Text with a comma says nothing about the numbers.
        assert_eq!(of(&["12.34", "ver nota, por favor"]), DecimalMark::Point);
        assert_eq!(of(&[]), DecimalMark::Point);

        let amounts = |values: [&str; 2]| {
            let rows = values.map(|value| ["05-03-2026", "LOJA", value]);
            read(&[&rows[0], &rows[1]]).map_amounts()
        };
        assert_eq!(amounts(["1.500", "2,00"]), [Ok(150_000), Ok(200)]);
        assert_eq!(
            amounts(["1.500", "2.00"]),
            [Err(RejectReason::AmountUnreadable), Ok(200)]
        );
    }

    // QA of cycle 10, finding 6: points for the cents and commas for the
    // thousands, only when the column leaves no doubt.
    #[test]
    fn qa6_commas_separate_thousands_when_the_whole_column_says_so() {
        let amounts = |values: &[&str]| -> Vec<Option<i64>> {
            let rows: Vec<_> = values
                .iter()
                .map(|value| ["05-03-2026", "LOJA", value])
                .collect();
            let rows: Vec<&[&str]> = rows.iter().map(|row| &row[..]).collect();
            read(&rows)
                .map_amounts()
                .into_iter()
                .map(Result::ok)
                .collect()
        };
        for (values, expected) in [
            (
                &["-1,234.56", "-2.00"][..],
                &[Some(-123_456), Some(-200)][..],
            ),
            (
                &["1,234,567.8 €", "5", "ver nota"],
                &[Some(123_456_780), Some(500), None],
            ),
            // Two separators of the same kind are never of cents.
            (&["1,234,567", "1.50"], &[Some(123_456_700), Some(150)]),
            // Now it is known what this is.
            (
                &["1,234.56", "1,234", "12.345x"],
                &[Some(123_456), Some(123_400), None],
            ),
            // Alone, or with values that prove nothing, it is not.
            (&["1,234"], &[None]),
            (&["1,234", "2.00"], &[None, None]),
            (&["1,234", "500"], &[None, Some(50_000)]),
            // The other convention, as before.
            (&["1.234,56", "1.500"], &[Some(123_456), Some(150_000)]),
            // Both are there: a value that has two readings is refused.
            (
                &["1,234.56", "12,34", "1.500", "1,234"],
                &[None, Some(1_234), None, None],
            ),
            (&["1,234.56", "1.234.567", "2.00"], &[None, None, None]),
            (&["1,234.56", "1.500", "2,00"], &[None, None, Some(200)]),
            (&["1,234.56", "12.345"], &[None, None]),
            // Groups that are none.
            (&["12,34.56"], &[None]),
            (&["1234,567.00", "2.00"], &[None, None]),
            (&["1,234.567", "2.00"], &[None, None]),
            (&["0001,234.56", "2.00"], &[None, None]),
        ] {
            assert_eq!(amounts(values), expected, "{values:?}");
        }
    }

    // A number of a cell is not evidence of what the texts mean.
    #[test]
    fn qa6_a_number_cell_casts_no_doubt_on_the_texts() {
        let lines =
            [("1,234.56", vec![]), ("12.345", vec![2]), ("-2", vec![2])].map(|(text, numbers)| {
                StatementLine {
                    numbers,
                    ..line(7, &["05-03-2026", "LOJA", text])
                }
            });
        let cents: Vec<_> = read_rows(&lines, positions(), today())
            .into_iter()
            .map(|row| row.ok().map(|row| row.amount.cents()))
            .collect();
        assert_eq!(cents, [Some(123_456), None, Some(-200)]);
    }

    /// The cents of rows with the header date, description, amount and `spare`
    /// more, cut at `separator`.
    fn cut(separator: char, spare: usize, rows: &[&str]) -> Vec<Option<i64>> {
        let lines: Vec<_> = rows
            .iter()
            .map(|row| {
                let text = format!("05-03-2026{separator}{row}");
                let fields: Vec<_> = text.split(separator).map(str::trim).collect();
                StatementLine {
                    separator: Some(separator),
                    ..line(7, &fields)
                }
            })
            .collect();
        let columns = ColumnPositions {
            count: 3 + spare,
            ..positions()
        };
        read_rows(&lines, columns, today())
            .into_iter()
            .map(|row| row.ok().map(|row| row.amount.cents()))
            .collect()
    }

    // Review of cycle 10, suggestion 3
    #[test]
    fn cut_what_a_comma_can_cut_off_an_amount_is_never_lost() {
        let none = |rows: &[&str]| {
            let read = cut(',', 2, rows);
            assert!(read.iter().all(Option::is_none), "{rows:?} {read:?}");
        };
        none(&["CAFE,-1,20"]);
        none(&["CAFE,0,45", "CAFE,-0,5", "CAFE,12,00"]);
        none(&[
            "CAFE,-1,20 €",
            "CAFE,-1,20 EUR",
            "CAFE,1,20-",
            "CAFE,1,20 D",
        ]);
        none(&["CAFE,-1.234,56", "CAFE,-2,50"]);
        // Thousands: of whole amounts, and of others with cents.
        none(&["CAFE,-1,234", "CAFE,-1,234.56", "CAFE,-1,234,567.00"]);
        // One value whole, or with a note, says nothing of the others.
        let some = cut(',', 1, &["CAFE,-5,x", "CAFE,-5,", "CAFE,-5", "CAFE,-1,20"]);
        assert_eq!(some, [Some(-500), Some(-500), Some(-500), None]);
        let some = cut(',', 1, &["CAFE,-2.00", "CAFE,-3.50,x", "CAFE,-1,234.56"]);
        assert_eq!(some, [Some(-200), Some(-350), None]);
        let some = cut(',', 1, &["CAFE,-2.00,x", "CAFE,-1,234.56"]);
        assert_eq!(some, [Some(-200), None]);
    }

    // The amount is what a comma cut off the column before it.
    #[test]
    fn cut_the_cents_of_the_column_before_are_not_the_amount() {
        for (rows, expected) in [
            (&["0,50,-20.00", "0,50,-3.00"][..], &[None, None][..]),
            (&["1,234.56,-5.00"], &[None]),
            (&["7,-20", "8,-30"], &[Some(-2_000), Some(-3_000)]),
            (&["7,20.00", "8,30"], &[Some(2_000), Some(3_000)]),
        ] {
            assert_eq!(cut(',', 1, rows), expected, "{rows:?}");
        }
    }

    // A column of its own after whole amounts.
    #[test]
    fn cut_a_number_beside_an_amount_is_not_always_a_part_of_it() {
        for (separator, rows, expected) in [
            // The last digits of a card.
            (
                ',',
                &["CAFE,-5,1234", "CAFE,-12,0045"][..],
                &[-500, -1_200][..],
            ),
            // Beside an amount that has its cents, whatever it is.
            (
                ',',
                &["CAFE,-1.20,20", "CAFE,-5.20,7", "CAFE,-2.00,"],
                &[-120, -520, -200],
            ),
            // Balances, with an amount without cents that shows how one is
            // written: `-10,1005.00` can be nothing else.
            (
                ',',
                &["CAFE,-5,995.00", "CAFE,-10,1005.00"],
                &[-500, -1_000],
            ),
            (',', &["CAFE,-5,12", "CAFE,-7,1005"], &[-500, -700]),
            (
                ',',
                &["CAFE,-5,995", "CAFE,-10,1005", "CAFE,-1,85.5"],
                &[-500, -1_000, -100],
            ),
            // No other separator is also the mark of the cents.
            (';', &["CAFE;-5;20", "CAFE;-1;234"], &[-500, -100]),
            ('\t', &["CAFE\t-5\t20", "CAFE\t-1\t234,56"], &[-500, -100]),
            // Balances in every row, or in most, or with every field written.
            (';', &["CAFE;-5,00;995,00"], &[-500]),
            (
                ';',
                &["CAFE;-5,00;995,00", "CAFE;-5,00;990,00", "CAFE;-5,00"],
                &[-500; 3],
            ),
            (
                ';',
                &["CAFE;-5,00;", "CAFE;-20,00;-21,50", "CAFE;-5,00;"],
                &[-500, -2_000, -500],
            ),
        ] {
            let expected: Vec<_> = expected.iter().copied().map(Some).collect();
            assert_eq!(cut(separator, 1, rows), expected, "{rows:?}");
        }
    }

    // In doubt: they are left out, and the person sees them.
    #[test]
    fn cut_what_cannot_be_told_apart_is_refused() {
        assert_eq!(cut(',', 1, &["CAFE,-5,12", "CAFE,-7,3"]), [None, None]);
        assert_eq!(cut(',', 1, &["CAFE,-5,995", "CAFE,-7,988"]), [None, None]);
        // The others write their cents, and always have a balance.
        let whole = cut(
            ',',
            1,
            &["CAFE,-2.50,97.50", "CAFE,-1,20", "CAFE,-1,234.56"],
        );
        assert_eq!(whole, [Some(-250), None, None]);
    }

    // The cases of QA: one cut row among good ones, whatever the others end with.
    #[test]
    fn cut_one_row_among_good_ones_is_left_out() {
        for good in ["CAFE,-2.50,", "CAFE,-2.50", "CAFE,-2.50,x", "CAFE,-3,"] {
            for bad in ["CAFE,-1,20", "CAFE,-1,234.56", "CAFE,-1,20,"] {
                let read = cut(',', 1, &[good, bad, good, good]);
                assert!(read[1].is_none(), "{good} {bad}");
                assert!(read[0].is_some() && read[2..].iter().all(Option::is_some));
            }
        }
    }

    // SP-005, Behavior 4c, accepted until now: a separator in the description, in
    // a file whose rows leave out their empty last cells.
    #[test]
    fn cut_a_number_of_the_description_is_not_the_amount() {
        for separator in [';', '\t', ','] {
            for moved in [
                "LOJA|12|-5.00",
                "LOJA|12.50|-5.00",
                "LOJA|12|-5",
                "LOJA|3|4|-5.00",
            ] {
                let rows = ["CAFE|-1.00", moved, "CAFE|-2.00", "CAFE|-3.00|nota"];
                let rows = rows.map(|row| row.replace('|', &separator.to_string()));
                let rows: Vec<_> = rows.iter().map(String::as_str).collect();
                let expected = [Some(-100), None, Some(-200), Some(-300)];
                assert_eq!(cut(separator, 2, &rows), expected, "{rows:?}");
            }
        }
    }

    trait MapAmounts {
        fn map_amounts(self) -> Vec<Result<i64, RejectReason>>;
    }

    impl MapAmounts for Vec<Result<(String, String, i64), RejectReason>> {
        fn map_amounts(self) -> Vec<Result<i64, RejectReason>> {
            self.into_iter()
                .map(|row| row.map(|(_, _, cents)| cents))
                .collect()
        }
    }

    #[test]
    fn a_description_loses_only_its_extra_spaces() {
        let clean = |text| clean_description(text);
        assert_eq!(
            clean("  COMPRA  4821\u{a0} FARMÁCIA   São João \t").as_deref(),
            Some("COMPRA 4821 FARMÁCIA São João")
        );
        assert_eq!(clean("=1+1").as_deref(), Some("=1+1"));
        assert_eq!(clean(" \u{a0}\t"), None);
    }

    #[test]
    fn the_first_failing_check_gives_the_reason() {
        use RejectReason::*;
        let rows = read(&[
            &["05-03-2026", "LOJA", "1.00", "x"],
            &["", "", "", "x"],
            &["05-03-2026", "", "", "x"],
            &["05-03-2026", "", "1.00", "x"],
            // Shorter than the header: what is missing is empty.
            &["05-03-2026", "LOJA"],
            &["05-03-2026", "LOJA", "1.00"],
            // Longer: the columns moved.
            &["05-03-2026", "LOJA", "1.00", "x", "", ""],
            &["", "LOJA", "SUL", "1.00", "x"],
        ]);
        let good = Ok(("2026-03-05".to_string(), "LOJA".to_string(), 100));
        assert_eq!(
            rows,
            [
                good.clone(),
                Err(DateUnreadable),
                Err(AmountUnreadable),
                Err(DescriptionMissing),
                Err(AmountUnreadable),
                good,
                Err(AmountUnreadable),
                Err(AmountUnreadable),
            ]
        );
    }

    #[test]
    fn a_row_with_moved_columns_does_not_choose_the_decimal_mark() {
        let rows = read(&[
            &["05-03-2026", "LOJA", "12.34", "x"],
            &["05-03-2026", "LOJA", "3,5", "12.34", "x"],
        ]);
        assert_eq!(
            rows.map_amounts(),
            [Ok(1_234), Err(RejectReason::AmountUnreadable)]
        );
    }

    // SP-005/TC-3 (rows)
    #[test]
    fn sp005_tc3_a_row_with_one_field_more_than_usual_has_its_columns_moved() {
        let good: &[&str] = &["05-03-2026", "LOJA", "-1.00", ""];
        let moved: &[&str] = &["05-03-2026", "LOJA", "12", "-5.00", ""];
        let ended: &[&str] = &["05-03-2026", "LOJA", "-1.00", "", ""];
        let refused = || Err(RejectReason::AmountUnreadable);
        let amounts = |rows: &[&[&str]]| read(rows).map_amounts();
        assert_eq!(amounts(&[good, moved]), [Ok(-100), refused()]);
        // Extra separators in every row, and in half of them: the smaller wins.
        assert_eq!(amounts(&[ended, ended]), [Ok(-100), Ok(-100)]);
        assert_eq!(amounts(&[ended, good]), [refused(), Ok(-100)]);
        assert_eq!(amounts(&[ended, ended, good]), [Ok(-100); 3]);
        // Rows shorter than the header do not make it narrower.
        let short: &[&str] = &["05-03-2026", "LOJA", "-1.00"];
        assert_eq!(amounts(&[short, short, good]), [Ok(-100); 3]);
        // Text beyond the header, in rows as wide as the others.
        assert_eq!(amounts(&[ended, ended, moved_with_text()])[2], refused());
    }

    fn moved_with_text() -> &'static [&'static str] {
        &["05-03-2026", "LOJA", "12", "-5.00", "x"]
    }

    // S-002/AC-3 (rows)
    #[test]
    fn s002_ac3_money_out_and_money_in_come_from_their_own_columns() {
        let columns = ColumnPositions {
            amount: AmountPositions::DebitCredit {
                debit: 2,
                credit: 3,
            },
            ..positions()
        };
        let amounts = |rows: &[[&str; 2]]| -> Vec<_> {
            let lines: Vec<_> = rows
                .iter()
                .map(|[debit, credit]| line(7, &["05-03-2026", "LOJA", debit, credit]))
                .collect();
            read_rows(&lines, columns, today())
                .into_iter()
                .map(|row| row.map(|row| row.amount.cents()))
                .collect()
        };
        let both = Err(RejectReason::DebitAndCreditBothFilled);
        let unreadable = Err(RejectReason::AmountUnreadable);
        for (debit, credit, expected) in [
            ("45,10", "", Ok(-4_510)),
            ("-45,10", "", Ok(-4_510)),
            ("", "1.234,56", Ok(123_456)),
            // A zero is as good as nothing.
            ("45,10", "0,00", Ok(-4_510)),
            ("0,00", "1,00", Ok(100)),
            ("1,00", "2,00", both),
            ("", "", unreadable),
            ("0,00", "0,00", unreadable),
            ("x", "", unreadable),
            ("x", "1,00", unreadable),
            ("1,00", "-", unreadable),
            ("", "-1,00", unreadable),
        ] {
            assert_eq!(amounts(&[[debit, credit]]), [expected], "{debit} {credit}");
        }
        // One convention for both columns.
        assert_eq!(
            amounts(&[["1.500", ""], ["", "2,00"]]),
            [Ok(-150_000), Ok(200)]
        );
        assert_eq!(
            amounts(&[["1.500", ""], ["", "2.00"]]),
            [unreadable, Ok(200)]
        );
    }

    // SP-005, Behavior 4a
    #[test]
    fn sp005_a_movement_has_a_date_and_an_amount() {
        for (fields, expected) in [
            (&["05-03-2026", "CAFE", "-1,20"][..], true),
            (&["2026-03-05", "CAFE", "1.234.567,00"], true),
            (&["x", "1234.56", "05/03/2026"], true),
            (&["05-03-2026", "CAFE", "-1,234.56"], true),
            (&["05-03-2026", "06-03-2026", "CAFE"], false),
            (&["05-03-2026", "CAFE", "x"], false),
            (&["Conta", "5", "EUR"], false),
            (&["Data", "Descrição", "Montante"], false),
        ] {
            assert_eq!(
                looks_like_a_movement(&line(1, fields)),
                expected,
                "{fields:?}"
            );
        }
        let with_number = StatementLine {
            numbers: vec![1],
            ..line(1, &["05-03-2026", "12.340000000000002"])
        };
        assert!(looks_like_a_movement(&with_number));
    }
}
