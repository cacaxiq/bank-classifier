//! The header names the product knows, inside the executable. Read only: a
//! new name is a change of data.

use bank_classifier_core::importing::{ColumnNameSource, ColumnNames};
use serde::Deserialize;

const PT_PT: &str = include_str!("../../starting_data/column-names.pt-PT.json");

pub struct EmbeddedColumnNames;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    date: Vec<String>,
    description: Vec<String>,
    amount: Vec<String>,
    debit: Vec<String>,
    credit: Vec<String>,
}

impl ColumnNameSource for EmbeddedColumnNames {
    fn column_names(&self) -> ColumnNames {
        let file: File =
            serde_json::from_str(PT_PT).expect("the embedded file is checked by a test");
        ColumnNames {
            date: file.date,
            description: file.description,
            amount: file.amount,
            debit: file.debit,
            credit: file.credit,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use bank_classifier_core::shared::normalize;

    use super::*;

    #[test]
    fn every_name_is_normalized_and_in_one_list_only() {
        let names = EmbeddedColumnNames.column_names();
        assert_eq!(names.date.len(), 11);
        assert_eq!(names.description.len(), 4);
        assert_eq!(names.amount.len(), 4);
        assert_eq!(names.debit.len(), 3);
        assert_eq!(names.credit.len(), 3);
        let mut seen = HashSet::new();
        let all = [
            names.date,
            names.description,
            names.amount,
            names.debit,
            names.credit,
        ];
        for name in all.concat() {
            assert_eq!(normalize(&name), name);
            assert!(!name.ends_with(['.', ':', ')']), "{name}");
            assert_ne!(name, "data valor", "the value date is never proposed");
            assert!(seen.insert(name.clone()), "{name} is there twice");
        }
    }
}
