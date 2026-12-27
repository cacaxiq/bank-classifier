use super::column_names::ColumnNames;

/// How the columns of a statement file are read. A column is named by the
/// text of its header.
#[derive(Clone, PartialEq, Eq)]
pub struct ColumnMapping {
    /// The line number of the header in the file.
    pub header_row: u32,
    pub date_column: String,
    pub description_column: String,
    pub amount: AmountColumns,
    /// Positive amounts are money out: every amount changes sign when read.
    /// Nothing while nobody has decided it; no with a debit and a credit
    /// column, which say it themselves.
    pub positive_is_spending: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmountColumns {
    /// One column with signed amounts: negative is money out.
    Signed(String),
    /// Money out in one column and money in in the other.
    DebitCredit { debit: String, credit: String },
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
    pub(super) fn columns(&self) -> Vec<&str> {
        let mut columns = vec![self.date_column.as_str(), &self.description_column];
        match &self.amount {
            AmountColumns::Signed(amount) => columns.push(amount),
            AmountColumns::DebitCredit { debit, credit } => {
                columns.extend([debit.as_str(), credit])
            }
        }
        columns
    }

    /// Whether every name can be one that a bank gives to a column. A date, an
    /// amount and an account number have digits, and so have the names the
    /// product gives to a column without one or with a repeated one. The few
    /// real names with a digit are the price of a rule without exceptions.
    ///
    /// And whether one of them is known for its role: the words of a line of
    /// account data, such as the name of its holder, have no digits (SP-005,
    /// Behavior 5b).
    pub fn has_only_real_names(&self, names: &ColumnNames) -> bool {
        let has_digit = |name: &&str| name.chars().any(char::is_numeric);
        !self.columns().iter().any(has_digit) && self.has_a_known_name(names)
    }

    fn has_a_known_name(&self, names: &ColumnNames) -> bool {
        names.is_date(&self.date_column)
            || names.is_description(&self.description_column)
            || match &self.amount {
                AmountColumns::Signed(amount) => names.is_amount(amount),
                AmountColumns::DebitCredit { debit, credit } => {
                    names.is_debit(debit) || names.is_credit(credit)
                }
            }
    }

    /// The same columns and sign, on whatever line the header is.
    pub(super) fn is_the_same_choice(&self, other: &Self) -> bool {
        let same_line = ColumnMapping {
            header_row: self.header_row,
            ..other.clone()
        };
        *self == same_line
    }

    /// Every column must be different from the others.
    pub fn has_distinct_columns(&self) -> bool {
        let columns = self.columns();
        let is_new = |(index, column)| !columns[..index].contains(column);
        columns.iter().enumerate().all(is_new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_columns_must_be_different() {
        let mapping = |date: &str, description: &str, amount: &str| ColumnMapping {
            header_row: 1,
            date_column: date.into(),
            description_column: description.into(),
            amount: AmountColumns::Signed(amount.into()),
            positive_is_spending: None,
        };
        assert!(mapping("a", "b", "c").has_distinct_columns());
        for (date, description, amount) in [("a", "a", "c"), ("a", "b", "a"), ("a", "b", "b")] {
            assert!(!mapping(date, description, amount).has_distinct_columns());
        }
        let separate = |debit: &str, credit: &str| ColumnMapping {
            amount: AmountColumns::DebitCredit {
                debit: debit.into(),
                credit: credit.into(),
            },
            ..mapping("a", "b", "")
        };
        assert!(separate("c", "d").has_distinct_columns());
        for (debit, credit) in [("c", "c"), ("a", "d"), ("c", "b"), ("b", "a")] {
            assert!(!separate(debit, credit).has_distinct_columns());
        }
    }

    fn known() -> ColumnNames {
        let list = |name: &str| vec![name.to_string()];
        ColumnNames {
            date: list("data"),
            description: list("descricao"),
            amount: list("montante"),
            debit: list("debito"),
            credit: list("credito"),
        }
    }

    // SP-005, Behavior 5b
    #[test]
    fn sp005_one_name_must_be_known_for_its_role() {
        let signed = |date: &str, description: &str, amount: &str| ColumnMapping {
            header_row: 1,
            date_column: date.into(),
            description_column: description.into(),
            amount: AmountColumns::Signed(amount.into()),
            positive_is_spending: None,
        };
        let separate = |debit: &str, credit: &str| ColumnMapping {
            amount: AmountColumns::DebitCredit {
                debit: debit.into(),
                credit: credit.into(),
            },
            ..signed("a", "b", "")
        };
        for (mapping, expected) in [
            (signed("Data", "b", "c"), true),
            (signed("a", "DESCRIÇÃO:", "c"), true),
            (signed("a", "b", "Montante (EUR)"), true),
            (separate("Débito", "d"), true),
            (separate("c", "Crédito"), true),
            (signed("Titular", "NOME INVENTADO", "Euro"), false),
            (separate("c", "d"), false),
            // Known names, each in the place of another.
            (signed("Montante", "Data", "Descrição"), false),
            (separate("Crédito", "Débito"), false),
            (signed("Data (valor)", "b", "c"), false),
        ] {
            assert_eq!(mapping.has_only_real_names(&known()), expected);
        }
    }

    #[test]
    fn a_name_with_a_digit_is_no_name() {
        let with = |name: &str| ColumnMapping {
            header_row: 1,
            date_column: "Data".into(),
            description_column: name.into(),
            amount: AmountColumns::Signed("Montante (EUR)".into()),
            positive_is_spending: None,
        };
        for name in ["Descrição", "Descrição.", "Tipo/Descrição"] {
            assert!(with(name).has_only_real_names(&known()), "{name}");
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
            assert!(!with(name).has_only_real_names(&known()), "{name}");
        }
    }
}
