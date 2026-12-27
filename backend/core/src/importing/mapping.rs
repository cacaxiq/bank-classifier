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
}

impl ColumnMapping {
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
        };
        assert!(mapping("a", "b", "c").has_distinct_columns());
        for (date, description, amount) in [("a", "a", "c"), ("a", "b", "a"), ("a", "b", "b")] {
            assert!(!mapping(date, description, amount).has_distinct_columns());
        }
    }
}
