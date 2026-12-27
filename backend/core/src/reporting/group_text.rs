//! The text to propose for a rule that takes a group (SP-009): out of the
//! description of its most recent transaction, looked for in every other one.

use std::cmp::Reverse;

use super::groups::{group_key, kept_number};
use super::ListedTransaction;
use crate::categorization::{
    is_name_of_shop, is_operation, is_operation_ended, letters, rule_text_of, Rule,
    MIN_LETTERS_ALONE,
};
use crate::shared::{normalize, without_invisible};

/// The descriptions that a rule for a direction looks at, whatever the period,
/// the account and the category: a rule looks at none of them.
pub(super) struct Descriptions {
    /// Normalized, each with the key of its group.
    all: Vec<(String, String)>,
}

/// A text that all the descriptions of a group have.
struct Common {
    text: String,
    /// Where it is in the description, with the punctuation around it.
    start: usize,
    end: usize,
    /// The description begins with it and goes on: it can be the name of the
    /// operation.
    goes_on: bool,
}

impl Descriptions {
    pub fn of(transactions: &[ListedTransaction]) -> Self {
        let read = |one: &ListedTransaction| {
            let description = normalize(&one.description);
            let key = group_key(&description);
            (description, key)
        };
        let all: Vec<_> = transactions.iter().map(read).collect();
        Descriptions { all }
    }

    /// `description` is of the most recent transaction of the group. The text
    /// is in every one of the group whenever there is one: the first name after
    /// the operation. What follows it, a city or the way it was paid, is never
    /// preferred, not even when it is in fewer others today: other shops of the
    /// same city come later, and an older rule wins. For the same reason,
    /// when only an operation is in all of them, the text leaves some out.
    ///
    /// Numbers are left out, or it would not take the next transaction, but for
    /// the one that says who was paid and for a description that any rule would
    /// propose whole, when the name takes others. A name of three letters is
    /// never alone: with what follows it, or the whole description.
    pub fn rule_text(&self, description: &str) -> String {
        let visible = without_invisible(description);
        let visible = visible.split_whitespace().collect::<Vec<_>>().join(" ");
        let key = group_key(&visible);
        let of_group: Vec<_> = self
            .all
            .iter()
            .filter(|(_, other)| *other == key)
            .map(|(description, _)| description.as_str())
            .collect();
        let is_in_all = |text: &str| {
            let text = normalize(text);
            of_group.iter().all(|one| one.contains(&text))
        };
        if let Some((written, alone)) = kept_number(&visible) {
            // The number alone is in all of them.
            return if is_in_all(&written) { written } else { alone };
        }
        let Some(name) = self.name(&visible, &key, &of_group) else {
            return cut(&visible);
        };
        if letters(&name.text) < MIN_LETTERS_ALONE {
            // It is inside other words, of shops that come later.
            let longer = with_what_follows(&visible, name.end, name.start, is_in_all);
            return longer.unwrap_or_else(|| cut(&visible));
        }
        let of_any_rule = rule_text_of(&visible);
        let has_digit = of_any_rule.contains(|one: char| one.is_ascii_digit());
        let taken = |text: &str| self.outside(&normalize(text), &key);
        if has_digit && is_in_all(&of_any_rule) && taken(&of_any_rule) < taken(&name.text) {
            return of_any_rule;
        }
        name.text
    }

    /// The first text that names the place, of those that all have.
    fn name(&self, visible: &str, key: &str, of_group: &[&str]) -> Option<Common> {
        let is_short = |one: &Common| letters(&one.text) < MIN_LETTERS_ALONE;
        let is_operation = |one: &Common| {
            let text = normalize(&one.text);
            of_group.iter().any(|all| is_operation(all, &text))
        };
        let texts = common_texts(visible, of_group);
        let has_long_number = of_group.iter().any(|one| is_operation_ended(one));
        let is_told_by_number = texts.first().is_some_and(is_operation);
        let has_name = texts.iter().any(|one| !is_operation(one));
        if has_long_number && has_name {
            return texts.into_iter().find(|one| !is_operation(one));
        }
        let mut texts = texts.into_iter();
        let (beginning, next) = (texts.next()?, texts.next());
        if !beginning.goes_on || is_short(&beginning) {
            return Some(beginning);
        }
        let others = || self.all.iter().filter(|(_, place)| place != key);
        let is_doubtful = next.as_ref().is_some_and(is_short);
        if others().next().is_none() {
            if is_told_by_number && has_letters_after(visible, beginning.end) {
                // What comes after the operation is too short to be a rule.
                return None;
            }
            // Nothing tells an operation from a shop: the longer one is in fewer
            // descriptions. Of equal ones, the first.
            let longest = |one: &Common| Reverse(letters(&one.text));
            let mut all: Vec<_> = [Some(beginning), next].into_iter().flatten().collect();
            all.extend(texts);
            all.sort_by_key(longest);
            return all.into_iter().next().filter(|_| !is_doubtful);
        }
        let is_shop = is_name_of_shop(
            &normalize(&beginning.text),
            is_doubtful,
            others().map(|(one, place)| (one.as_str(), place.as_str())),
        );
        if is_shop {
            Some(beginning)
        } else {
            next
        }
    }

    /// How many descriptions of other groups have the text.
    fn outside(&self, text: &str, key: &str) -> usize {
        let others = self.all.iter().filter(|(_, place)| place != key);
        others.filter(|(one, _)| one.contains(text)).count()
    }
}

/// Whether there is a letter after a position of a description.
fn has_letters_after(description: &str, position: usize) -> bool {
    description[position..].contains(char::is_alphabetic)
}

/// A name with the words around it that all have, whole, when there is one
/// after it at least: then it is not the beginning of a longer name.
fn with_what_follows(
    visible: &str,
    name_end: usize,
    name_start: usize,
    is_in_all: impl Fn(&str) -> bool,
) -> Option<String> {
    let start_of_word = visible[..name_start]
        .rfind(' ')
        .map_or(0, |space| space + 1);
    let is_fit = |text: &str| text.chars().count() <= Rule::MAX_TEXT_LENGTH && is_in_all(text);
    let ends = (name_end..=visible.len()).filter(|end| {
        *end == visible.len()
            || visible
                .get(*end..)
                .is_some_and(|rest| rest.starts_with(' '))
    });
    let end = ends
        .take_while(|end| is_fit(&visible[start_of_word..*end]))
        .last()?;
    if !visible[name_end..end].contains(char::is_alphanumeric) {
        return None;
    }
    let starts = (0..=start_of_word).rev().filter(|start| {
        *start == 0
            || visible
                .get(..*start)
                .is_some_and(|before| before.ends_with(' '))
    });
    let start = starts
        .take_while(|start| is_fit(&visible[*start..end]))
        .last()?;
    Some(visible[start..end].to_string())
}

/// The longest sequences of words, without a digit, that all the descriptions
/// of a group have, in their order.
fn common_texts(visible: &str, of_group: &[&str]) -> Vec<Common> {
    let words = words(visible);
    let text_of = |first: usize, last: usize| {
        let (start, end) = (words[first].start, words[last].end);
        let is_around = |one: char| !one.is_alphanumeric();
        cut(visible[start..end].trim_matches(is_around))
    };
    let is_in_all = |text: &str| of_group.iter().all(|one| one.contains(text));
    let mut found = Vec::new();
    let mut next = 0;
    while next < words.len() {
        let is_whole_until = |last: usize| {
            words[next].piece == words[last].piece && {
                is_in_all(&normalize(&text_of(next, last)))
            }
        };
        let last = (next..words.len())
            .take_while(|last| is_whole_until(*last))
            .last();
        let Some(last) = last else {
            next += 1;
            continue;
        };
        let text = text_of(next, last);
        let normalized = normalize(&text);
        if normalized.chars().count() >= Rule::MIN_TEXT_LENGTH
            && normalized.chars().any(char::is_alphabetic)
        {
            found.push(Common {
                text,
                start: words[next].start,
                end: words[last].end,
                goes_on: next == 0 && visible[words[last].end..].contains(char::is_alphanumeric),
            });
        }
        next = last + 1;
    }
    found
}

struct Word {
    start: usize,
    end: usize,
    /// Words with a digit between them are of different pieces.
    piece: usize,
}

/// The words of a text and, as others, the parts of one that has digits.
fn words(text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut piece = 0;
    for (position, one) in text.char_indices() {
        if one.is_ascii_digit() {
            piece += 1;
        } else if !one.is_whitespace() {
            let end = position + one.len_utf8();
            match words.last_mut() {
                Some(word) if word.end == position && word.piece == piece => word.end = end,
                _ => words.push(Word {
                    start: position,
                    end,
                    piece,
                }),
            }
        }
    }
    words
}

fn cut(text: &str) -> String {
    let cut: String = text.chars().take(Rule::MAX_TEXT_LENGTH).collect();
    cut.trim_end().to_string()
}
