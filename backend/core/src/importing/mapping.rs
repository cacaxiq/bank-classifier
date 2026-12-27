/// How the columns of a statement file are read. A column is named by the
/// text of its header.
#[derive(Clone, PartialEq, Eq)]
pub struct ColumnMapping {
    /// The line number of the header in the file.
    pub header_row: u32,
    pub date_column: String,
    pub description_column: String,
    /// One column with signed amounts: negative is money out.
    pub amount_column: String,
    /// Positive amounts are money out: every amount changes sign when read.
    /// Nothing while nobody has decided it.
    pub positive_is_spending: Option<bool>,
}

/// Why a mapping is not remembered: a column of it could be taken for another
/// one in the next file, or its name is not one and may be personal data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRemembered {
    WithoutName,
    NameRepeated,
    NameLikeData,
}

impl ColumnMapping {
    pub(super) fn columns(&self) -> [&str; 3] {
        [
            &self.date_column,
            &self.description_column,
            &self.amount_column,
        ]
    }

    /// Whether every name can be one that a bank gives to a column. A date, an
    /// amount and an account number have digits, and so have the names the
    /// product gives to a column without one or with a repeated one. The few
    /// real names with a digit are the price of a rule without exceptions.
    pub fn has_only_real_names(&self) -> bool {
        let has_digit = |name: &&str| name.chars().any(char::is_numeric);
        !self.columns().iter().any(has_digit)
    }

    /// The same columns and sign, on whatever line the header is.
    pub(super) fn is_the_same_choice(&self, other: &Self) -> bool {
        self.columns() == other.columns() && self.positive_is_spending == other.positive_is_spending
    }

    /// The three columns must be different.
    pub fn has_distinct_columns(&self) -> bool {
        self.date_column != self.description_column
            && self.date_column != self.amount_column
            && self.description_column != self.amount_column
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_columns_must_be_different() {
        let mapping = |date: &str, description: &str, amount: &str| ColumnMapping {
            header_row: 1,
            date_column: date.into(),
            description_column: description.into(),
            amount_column: amount.into(),
            positive_is_spending: None,
        };
        assert!(mapping("a", "b", "c").has_distinct_columns());
        for (date, description, amount) in [("a", "a", "c"), ("a", "b", "a"), ("a", "b", "b")] {
            assert!(!mapping(date, description, amount).has_distinct_columns());
        }
    }

    #[test]
    fn a_name_with_a_digit_is_no_name() {
        let with = |name: &str| ColumnMapping {
            header_row: 1,
            date_column: "Data".into(),
            description_column: name.into(),
            amount_column: "Montante (EUR)".into(),
            positive_is_spending: None,
        };
        for name in ["Descrição", "Descrição.", "Tipo/Descrição"] {
            assert!(with(name).has_only_real_names(), "{name}");
        }
        for name in [
            "05-03-2026",
            "-5,00",
            "0000 0000",
            "PT50 INVENTADO",
            "Saldo 5 EUR",
            "Coluna 3",
            "Valor (2)",
            "٣",
        ] {
            assert!(!with(name).has_only_real_names(), "{name}");
        }
    }
}
