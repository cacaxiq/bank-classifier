//! Transactions of the same place, whatever numbers their descriptions have
//! (architecture 5.2). Calculated at every reading; the key is never sent.

use std::cmp::Reverse;
use std::collections::HashMap;

use super::ListedTransaction;
use crate::shared::{normalize, Money};

/// How many groups a summary tells.
const TOP: usize = 10;

/// The transactions of one place.
#[derive(Clone, PartialEq, Eq)]
pub struct Group {
    /// The id of its most recent transaction.
    pub id: String,
    pub name: String,
    pub transaction_count: u32,
    /// As a positive amount.
    pub total: Money,
}

/// What the descriptions of one place have in common: the normalized
/// description without its sequences of digits. When no letter is left, the
/// normalized description itself, so that rows that are only a number are not
/// all put together.
pub(super) fn group_key(description: &str) -> String {
    let normalized = normalize(description);
    let key = without_digits(&normalized);
    if has_letter(&key) {
        key
    } else {
        normalized
    }
}

/// The name of the group of a transaction: its description as it is written,
/// without what the key leaves out.
fn group_name(description: &str) -> String {
    let name = without_digits(description);
    if has_letter(&name) {
        name
    } else {
        description.to_string()
    }
}

fn without_digits(text: &str) -> String {
    let left: String = text
        .chars()
        .filter(|character| !character.is_ascii_digit())
        .collect();
    left.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_letter(text: &str) -> bool {
    text.chars().any(char::is_alphabetic)
}

/// The groups where most money went, the largest total first, then by name.
/// `spent` has only money out.
pub(super) fn top_groups(spent: Vec<ListedTransaction>) -> Vec<Group> {
    let mut groups: HashMap<String, Vec<ListedTransaction>> = HashMap::new();
    for transaction in spent {
        let key = group_key(&transaction.description);
        groups.entry(key).or_default().push(transaction);
    }
    let mut groups: Vec<_> = groups
        .into_iter()
        .map(|(key, transactions)| {
            let total: i64 = transactions.iter().map(|one| -one.amount.cents()).sum();
            (Reverse(total), key, transactions)
        })
        .collect();
    // The key is the name, normalized.
    groups.sort_unstable_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    groups
        .into_iter()
        .take(TOP)
        .filter_map(|(Reverse(total), _, transactions)| {
            let count = transactions.len();
            let newest = transactions.into_iter().min_by(|one, other| {
                let by_date = other.movement_date.cmp(&one.movement_date);
                by_date.then_with(|| one.id.cmp(&other.id))
            })?;
            Some(Group {
                name: group_name(&newest.description),
                id: newest.id,
                // The store holds far fewer than this can count.
                transaction_count: u32::try_from(count).unwrap_or(u32::MAX),
                total: Money::from_cents(total),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use time::{Date, Month};

    use super::*;

    #[test]
    fn sp012_the_key_leaves_out_case_accents_spaces_and_digits() {
        for (description, key) in [
            ("COMPRA 1234 PINGO DOCE GAIA", "compra pingo doce gaia"),
            ("Compra 5521 Pingo  Doce Gaia", "compra pingo doce gaia"),
            ("FARMÁCIA São João 7", "farmacia sao joao"),
            ("LOJA22", "loja"),
            ("12 LOJA 3 AZUL 4", "loja azul"),
            // No letter is left.
            ("123456", "123456"),
            ("12/03  99", "12/03 99"),
            ("***", "***"),
            // One letter is enough.
            ("1234 A", "a"),
        ] {
            assert_eq!(group_key(description), key, "{description:?}");
        }
    }

    #[test]
    fn sp012_the_name_is_the_description_without_its_digits() {
        for (description, name) in [
            ("Compra 5521 Pingo  Doce Gaia", "Compra Pingo Doce Gaia"),
            ("FARMÁCIA 7", "FARMÁCIA"),
            ("123456", "123456"),
            ("12/03 99", "12/03 99"),
        ] {
            assert_eq!(group_name(description), name, "{description:?}");
        }
    }

    fn spent(id: &str, day: u8, description: &str, cents: i64) -> ListedTransaction {
        ListedTransaction {
            id: id.into(),
            movement_date: Date::from_calendar_date(2026, Month::March, day).unwrap(),
            description: description.into(),
            amount: Money::from_cents(-cents),
        }
    }

    fn told(groups: &[Group]) -> Vec<(&str, &str, u32, i64)> {
        groups
            .iter()
            .map(|one| {
                let total = one.total.cents();
                (&*one.id, &*one.name, one.transaction_count, total)
            })
            .collect()
    }

    #[test]
    fn sp012_a_group_is_named_by_its_most_recent_transaction() {
        let groups = top_groups(vec![
            spent("a", 5, "Loja 1", 100),
            spent("c", 9, "loja 2", 10),
            spent("b", 9, "LOJA 3", 1),
        ]);
        assert_eq!(told(&groups), [("b", "LOJA", 3, 111)]);
        assert!(top_groups(Vec::new()).is_empty());
    }

    #[test]
    fn sp012_the_ten_largest_are_told_and_equal_ones_go_by_name() {
        let mut all: Vec<_> = ('A'..='L')
            .map(|name| spent("x", 5, &format!("LOJA {name}"), 100))
            .collect();
        all.reverse();
        all.push(spent("x", 5, "ZEBRA", 101));
        all.push(spent("x", 5, "água", 100));
        let groups = top_groups(all);
        let names: Vec<_> = groups.iter().map(|one| one.name.as_str()).collect();
        let expected = [
            "ZEBRA", "água", "LOJA A", "LOJA B", "LOJA C", "LOJA D", "LOJA E", "LOJA F", "LOJA G",
            "LOJA H",
        ];
        assert_eq!(names, expected);
    }
}
