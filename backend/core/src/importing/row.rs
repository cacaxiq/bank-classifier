//! Reading the rows of the table: date, amount and description (SP-003,
//! Behavior 6).

use time::{Date, Duration, Month};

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

/// Where the three mapped columns are in a line, and how many columns the
/// header has.
#[derive(Debug, Clone, Copy)]
pub(super) struct ColumnPositions {
    pub date: usize,
    pub description: usize,
    pub amount: usize,
    pub count: usize,
}

/// Reads every row, with one decimal convention for the whole file. `today`
/// tells the dates that are too far ahead.
pub(super) fn read_rows(
    lines: &[StatementLine],
    positions: ColumnPositions,
    today: Date,
) -> Vec<Result<StatementRow, RejectReason>> {
    // In a row whose columns moved, that cell is not an amount.
    let amounts = lines
        .iter()
        .filter(|line| !has_moved_columns(line, positions.count))
        .map(|line| field(line, positions.amount));
    let decimal_mark = DecimalMark::of(amounts);
    lines
        .iter()
        .map(|line| read_row(line, positions, decimal_mark, today))
        .collect()
}

fn read_row(
    line: &StatementLine,
    positions: ColumnPositions,
    decimal_mark: DecimalMark,
    today: Date,
) -> Result<StatementRow, RejectReason> {
    if has_moved_columns(line, positions.count) {
        return Err(RejectReason::AmountUnreadable);
    }
    Ok(StatementRow {
        number: line.number,
        movement_date: parse_date(field(line, positions.date))
            .filter(|date| is_plausible(*date, today))
            .ok_or(RejectReason::DateUnreadable)?,
        amount: parse_amount(field(line, positions.amount), decimal_mark)
            .ok_or(RejectReason::AmountUnreadable)?,
        description: clean_description(field(line, positions.description))
            .ok_or(RejectReason::DescriptionMissing)?,
    })
}

/// A field that is missing at the end of a line is empty.
fn field(line: &StatementLine, position: usize) -> &str {
    line.fields.get(position).map_or("", String::as_str)
}

/// Text beyond the last column of the header: a separator inside a text moved
/// the columns of this row.
fn has_moved_columns(line: &StatementLine, column_count: usize) -> bool {
    line.fields
        .iter()
        .skip(column_count)
        .any(|field| !field.is_empty())
}

/// `dd-mm-yyyy` or `dd/mm/yyyy`, and a day that exists.
fn parse_date(text: &str) -> Option<Date> {
    let separator = if text.contains('/') { '/' } else { '-' };
    let mut parts = text.split(separator);
    let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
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
}

impl DecimalMark {
    /// A comma when any number of the amount column has one.
    fn of<'a>(mut amounts: impl Iterator<Item = &'a str>) -> Self {
        let has_comma = amounts.any(|text| {
            let (_, digits) = split_sign(&compact(text));
            digits.contains(',')
                && digits
                    .chars()
                    .all(|character| character.is_ascii_digit() || ".,".contains(character))
        });
        if has_comma {
            DecimalMark::Comma
        } else {
            DecimalMark::Point
        }
    }
}

/// From text to whole cents, without a floating-point number on the way.
fn parse_amount(text: &str, decimal_mark: DecimalMark) -> Option<Money> {
    let (negative, digits) = split_sign(&compact(text));
    let mark = match decimal_mark {
        DecimalMark::Comma => ',',
        DecimalMark::Point => '.',
    };
    let (integer, decimals) = match digits.split_once(mark) {
        Some((integer, decimals)) => (integer, Some(decimals)),
        None => (digits.as_str(), None),
    };
    let integer = match decimal_mark {
        DecimalMark::Comma => join_thousands(integer)?,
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
fn compact(text: &str) -> String {
    text.chars()
        .filter(|character| *character != '€' && !character.is_whitespace())
        .collect()
}

/// Whether the amount is negative, and the amount without its sign.
fn split_sign(text: &str) -> (bool, String) {
    match text.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, text.strip_prefix('+').unwrap_or(text).to_string()),
    }
}

/// `1.234.567` without its points, which must separate groups of three.
fn join_thousands(text: &str) -> Option<String> {
    let mut groups = text.split('.');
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
        }
    }

    /// Reads rows of the columns date, description, amount and one more.
    fn read(rows: &[&[&str]]) -> Vec<Result<(String, String, i64), RejectReason>> {
        let lines: Vec<_> = rows.iter().map(|fields| line(7, fields)).collect();
        let positions = ColumnPositions {
            date: 0,
            description: 1,
            amount: 2,
            count: 4,
        };
        let today = Date::from_calendar_date(2026, Month::December, 27).unwrap();
        read_rows(&lines, positions, today)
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
            "2026-03-05",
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
            // Longer: harmless when empty, otherwise the columns moved.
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
                good.clone(),
                good,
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
}
