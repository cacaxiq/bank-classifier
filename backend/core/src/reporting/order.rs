//! The order in which the transactions of a list are worth looking at
//! (architecture 5.2).

use std::cmp::Reverse;
use std::collections::HashMap;

use time::Date;

use crate::categorization::rule_text_of;
use crate::shared::{normalize, Direction, Money};

/// The order of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionOrder {
    /// The newest movement first.
    Newest,
    /// The transactions that one rule would take together first.
    MostRepeated,
}

/// What the order and the groups look at in a transaction.
pub struct ListedTransaction {
    pub id: String,
    pub movement_date: Date,
    pub description: String,
    pub amount: Money,
    pub category_id: String,
    pub category_name: String,
}

/// The ids by how often the place repeats: sets with the same normalized rule
/// text and the same direction, the largest first, then by the text, money out
/// before money in. Inside a set they stay in the order in which they are
/// given.
pub(super) fn most_repeated_first(transactions: Vec<ListedTransaction>) -> Vec<String> {
    let mut sets: HashMap<(String, bool), Vec<String>> = HashMap::new();
    for transaction in transactions {
        let text = normalize(&rule_text_of(&transaction.description));
        let is_in = transaction.amount.direction() == Direction::In;
        sets.entry((text, is_in)).or_default().push(transaction.id);
    }
    let mut sets: Vec<_> = sets.into_iter().collect();
    sets.sort_unstable_by(|(key, ids), (other_key, other_ids)| {
        (Reverse(ids.len()), key).cmp(&(Reverse(other_ids.len()), other_key))
    });
    sets.into_iter().flat_map(|(_, ids)| ids).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The positions of the transactions given, in the new order.
    fn ordered(transactions: &[(&str, i64)]) -> Vec<usize> {
        let listed = transactions
            .iter()
            .enumerate()
            .map(|(position, (description, cents))| ListedTransaction {
                id: position.to_string(),
                movement_date: Date::MIN,
                description: description.to_string(),
                amount: Money::from_cents(*cents),
                category_id: String::new(),
                category_name: String::new(),
            })
            .collect();
        let ids = most_repeated_first(listed).into_iter();
        ids.map(|id| id.parse().unwrap()).collect()
    }

    // SP-010/TC-5
    #[test]
    fn sp010_tc5_the_largest_set_comes_first_whatever_the_numbers() {
        let transactions = [
            ("COMPRA 0001 SOZINHA", -1),
            ("COMPRA 0002 PADARIA AZUL", -1),
            ("COMPRA 0003 Ginásio Fitup", -1),
            ("COMPRA 0004 PADARIA AZUL", -900),
            ("COMPRA 0005 GINASIO FITUP", -1),
            ("DEB 0006 GINASIO  FITUP", -1),
        ];
        assert_eq!(ordered(&transactions), [2, 4, 5, 1, 3, 0]);
        assert_eq!(ordered(&[]), [0; 0]);
    }

    #[test]
    fn sets_as_large_go_by_the_text_and_each_keeps_its_order() {
        let transactions = [
            ("ZEBRA", -1),
            ("ÁGUA", -1),
            ("ZEBRA", -2),
            ("BOLA", -1),
            ("agua", -2),
        ];
        assert_eq!(ordered(&transactions), [1, 4, 0, 2, 3]);
    }

    #[test]
    fn the_same_text_in_the_two_directions_is_two_sets_money_out_first() {
        let transactions = [
            ("LOJA", 100),
            ("LOJA", -100),
            ("OUTRA", -1),
            ("OUTRA", -1),
            // Nothing moved: money in, as everywhere.
            ("LOJA", 0),
            ("LOJA", -50),
            ("LOJA", -70),
        ];
        assert_eq!(ordered(&transactions), [1, 5, 6, 0, 4, 2, 3]);
        assert_eq!(ordered(&[("LOJA", 1), ("LOJA", -1)]), [1, 0]);
    }
}
