//! Rows in which the separator of a text was also inside a value that is not
//! between quotes, so that a part of an amount, or of the description, is in the
//! place of the amount and looks like one. The rows that have more fields than
//! the others are told in `row`; here are those that have not, because the last
//! columns of the header are empty.
//!
//! Nothing is guessed: such a row is left out, and the person sees it.

use super::row::{is_number, is_signed_or_with_cents, split_sign, without_spaces};
use super::statement::StatementLine;

/// Which of the lines cannot be told from one that was cut. `amounts` are the
/// columns of the amounts, from left to right. The lines that are already known
/// to have moved are nothing.
pub(super) fn in_doubt(lines: &[Option<&StatementLine>], amounts: &[usize]) -> Vec<bool> {
    let known: Vec<_> = lines.iter().flatten().copied().collect();
    let by_a_comma = Pairs::of(&known, amounts);
    let by_a_description = Later::of(&known, amounts);
    lines
        .iter()
        .map(|line| {
            line.is_some_and(|line| {
                by_a_comma.are_in_doubt(line) || by_a_description.is_in_doubt(line)
            })
        })
        .collect()
}

/// `-1,20` and `-1,234.56` in a file separated by commas are two fields, one of
/// them an amount and the other beside it, before or after.
struct Pairs {
    /// The column of the first of the two, and up to how many fields a line can
    /// have so that its two are two values, and not one.
    columns: Vec<(usize, usize)>,
}

impl Pairs {
    fn of(lines: &[&StatementLine], amounts: &[usize]) -> Self {
        let before = amounts.iter().filter_map(|amount| amount.checked_sub(1));
        let mut lefts: Vec<_> = before.chain(amounts.iter().copied()).collect();
        lefts.sort_unstable();
        lefts.dedup();
        let certain: Vec<_> = lines
            .iter()
            .filter(|line| !lefts.iter().any(|left| could_be_one_value(line, *left)))
            .collect();
        // The other lines tell it, when every one of them has two numbers there
        // and one of them has a first number without cents, as this one: the
        // column after it is then one of numbers that is always filled. The line
        // must also be no longer than they are.
        let longest = |left: usize| {
            let with_the_first = certain.iter().filter(|line| is_number(field(line, left)));
            let has_both = |line: &&&&StatementLine| is_number(field(line, left + 1));
            let is_alike = with_the_first.clone().all(|line| has_both(&line))
                && with_the_first
                    .clone()
                    .any(|line| is_whole(field(line, left)));
            let shortest = with_the_first.map(|line| line.fields.len()).min();
            shortest.filter(|_| is_alike).unwrap_or(0)
        };
        Pairs {
            columns: lefts
                .into_iter()
                .map(|left| (left, longest(left)))
                .collect(),
        }
    }

    fn are_in_doubt(&self, line: &StatementLine) -> bool {
        self.columns
            .iter()
            .any(|(left, longest)| could_be_one_value(line, *left) && line.fields.len() > *longest)
    }
}

/// `-1` and `20`, `-1.234` and `56 EUR`, `-1` and `234.56`.
fn could_be_one_value(line: &StatementLine, left: usize) -> bool {
    if line.separator != Some(',') || !is_whole(field(line, left)) {
        return false;
    }
    let (_, first) = split_sign(&without_spaces(field(line, left)));
    let second = without_unit(field(line, left + 1));
    let (group, cents) = second.split_once('.').unwrap_or((&second, "0"));
    let are_cents = matches!(second.len(), 1 | 2) && only_digits(&second);
    let are_thousands =
        first.len() <= 3 && group.len() == 3 && only_digits(group) && only_digits(cents);
    are_cents || are_thousands
}

/// `LOJA; 12;-5,00`: the amount is what the description had after the separator,
/// and the real one is further on. Few lines have a number there, and others are
/// shorter; a balance is there in most of them.
struct Later<'a> {
    amounts: &'a [usize],
    /// Of the lines without a number there; nothing when it says nothing.
    shortest: Option<usize>,
}

impl<'a> Later<'a> {
    fn of(lines: &[&StatementLine], amounts: &'a [usize]) -> Self {
        let has_none = |line: &&&StatementLine| !has_a_later_amount(line, amounts);
        let without = lines.iter().filter(has_none);
        let are_most = without.clone().count() * 2 >= lines.len();
        let shortest = without.map(|line| line.fields.len()).min();
        Later {
            amounts,
            shortest: shortest.filter(|_| are_most),
        }
    }

    fn is_in_doubt(&self, line: &StatementLine) -> bool {
        self.shortest
            .is_some_and(|length| length < line.fields.len())
            && has_a_later_amount(line, self.amounts)
    }
}

fn has_a_later_amount(line: &StatementLine, amounts: &[usize]) -> bool {
    let after = amounts.iter().max().map_or(0, |last| last + 1);
    let mut later = line.fields.iter().skip(after);
    // The cells of a spreadsheet do not move.
    line.separator.is_some() && later.any(|field| is_signed_or_with_cents(field))
}

fn field(line: &StatementLine, position: usize) -> &str {
    line.fields.get(position).map_or("", String::as_str)
}

/// Digits, with points between groups of three or none.
fn is_whole(text: &str) -> bool {
    let (_, digits) = split_sign(&without_spaces(text));
    only_digits(&digits.replace('.', ""))
        && !digits.starts_with('.')
        && digits.split('.').skip(1).all(|group| group.len() == 3)
}

/// Without what may come after a number: a sign, or up to three letters, as the
/// currency or `D` for a debit.
fn without_unit(text: &str) -> String {
    let text = without_spaces(text);
    let number = text.trim_end_matches(|one: char| one.is_alphabetic() || "+-".contains(one));
    let is_unit = text[number.len()..].chars().count() <= 3;
    (if is_unit { number } else { &text }).to_string()
}

fn only_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
