//! The header names the product knows, and how a header is compared with them
//! (SP-003, Behavior 4; SP-005, Behaviors 4b and 5).

use crate::shared::normalize;

/// The header names known for each role, normalized, in order of preference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnNames {
    pub date: Vec<String>,
    pub description: Vec<String>,
    pub amount: Vec<String>,
    /// Money out, in a column of its own.
    pub debit: Vec<String>,
    /// Money in, in a column of its own.
    pub credit: Vec<String>,
}

/// Where the known header names come from.
pub trait ColumnNameSource {
    fn column_names(&self) -> ColumnNames;
}

/// The columns whose names are known, by their positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Roles {
    pub date: Role,
    pub description: Role,
    pub amount: AmountRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AmountRole {
    Signed(Role),
    DebitCredit(Role, Role),
}

/// The column for a role; nothing when two or more have the name for it, as
/// with one column for each currency.
pub(super) type Role = Option<usize>;

impl ColumnNames {
    pub(super) fn is_date(&self, header: &str) -> bool {
        matches(&self.date, header) && !is_value_date(header)
    }

    pub(super) fn is_description(&self, header: &str) -> bool {
        matches(&self.description, header)
    }

    pub(super) fn is_amount(&self, header: &str) -> bool {
        matches(&self.amount, header)
    }

    pub(super) fn is_debit(&self, header: &str) -> bool {
        matches(&self.debit, header)
    }

    pub(super) fn is_credit(&self, header: &str) -> bool {
        matches(&self.credit, header)
    }

    /// The columns of a header that has a name for every role. A debit and a
    /// credit name are looked for only when no name is of a signed amount.
    pub(super) fn roles(&self, header: &[String]) -> Option<Roles> {
        let texts: Vec<_> = header.iter().map(|text| comparable(text)).collect();
        let dates: Vec<_> = header
            .iter()
            .zip(&texts)
            .map(|(whole, text)| match is_value_date(whole) {
                true => String::new(),
                false => text.clone(),
            })
            .collect();
        let amount = match role(&self.amount, &texts) {
            Some(amount) => AmountRole::Signed(amount),
            None => {
                AmountRole::DebitCredit(role(&self.debit, &texts)?, role(&self.credit, &texts)?)
            }
        };
        Some(Roles {
            date: role(&self.date, &dates)?,
            description: role(&self.description, &texts)?,
            amount,
        })
    }
}

/// The column with the first of the known names that is there; nothing when
/// none is.
fn role(known: &[String], texts: &[String]) -> Option<Role> {
    known.iter().find_map(|name| {
        let mut columns = (0..texts.len()).filter(|index| texts[*index] == *name);
        let first = columns.next()?;
        Some(columns.next().is_none().then_some(first))
    })
}

fn matches(known: &[String], header: &str) -> bool {
    known.contains(&comparable(header))
}

/// `Data (valor)` is the date from which the money counts, not the one of the
/// movement.
fn is_value_date(header: &str) -> bool {
    let normalized = normalize(header);
    let inside = normalized.split('(').skip(1);
    inside
        .filter_map(|text| text.split(')').next())
        .flat_map(|text| text.split(|one: char| !one.is_alphanumeric()))
        .any(|word| word == "valor")
}

/// A header text as it is compared with the known names: normalized, without
/// a final `.` or `:` and without a final text in parentheses.
fn comparable(text: &str) -> String {
    let normalized = normalize(text);
    let mut rest = normalized.as_str();
    loop {
        let before = rest;
        rest = rest.strip_suffix(['.', ':']).unwrap_or(rest).trim_end();
        if rest.ends_with(')') {
            if let Some(start) = rest.rfind('(') {
                rest = rest[..start].trim_end();
            }
        }
        if rest == before {
            return rest.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> ColumnNames {
        let list = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
        ColumnNames {
            date: list(&["data lancamento", "data"]),
            description: list(&["descricao"]),
            amount: list(&["montante", "valor"]),
            debit: list(&["debito", "valor a debito"]),
            credit: list(&["credito"]),
        }
    }

    fn roles(header: &str) -> Option<Roles> {
        let header: Vec<_> = header.split(';').map(str::to_string).collect();
        names().roles(&header)
    }

    #[test]
    fn a_name_loses_only_what_banks_add_to_it() {
        assert_eq!(comparable("Data mov.:"), "data mov");
        assert_eq!(comparable("Montante (EUR):"), "montante");
        assert_eq!(comparable("(EUR)"), "");
        assert_eq!(comparable("a)"), "a)");
    }

    // SP-005/TC-6
    #[test]
    fn sp005_tc6_a_date_with_valor_in_parentheses_is_the_value_date() {
        let date = |header: &str| roles(header).map(|roles| roles.date);
        assert_eq!(
            date("Data (valor);Data (lançamento);Descrição;Montante"),
            Some(Some(1))
        );
        for value_date in ["Data (Valor)", "Data (de valor):", "Data (valor) (EUR)"] {
            assert_eq!(date(&format!("{value_date};Descrição;Montante")), None);
        }
        for other in ["Data (valores)", "Data valor (x", "Data"] {
            let found = date(&format!("Data;{other};Descrição;Montante"));
            assert!(found.is_some(), "{other}");
        }
    }

    // SP-005/TC-6
    #[test]
    fn sp005_tc6_two_columns_with_the_name_of_a_role_leave_it_to_the_person() {
        let amount = |header| roles(header).unwrap().amount;
        assert_eq!(
            amount("Data;Descrição;Montante (USD);Montante (EUR)"),
            AmountRole::Signed(None)
        );
        // A less preferred name twice does not matter.
        assert_eq!(
            amount("Data;Descrição;Valor (USD);Valor (EUR);Montante"),
            AmountRole::Signed(Some(4))
        );
        assert_eq!(
            amount("Data;Descrição;Débito (USD);Débito (EUR);Crédito"),
            AmountRole::DebitCredit(None, Some(4))
        );
        assert_eq!(roles("Data;Data;Descrição;Valor").unwrap().date, None);
        assert_eq!(
            roles("Data;Descrição;Descrição;Valor").unwrap().description,
            None
        );
    }

    // SP-005, Behavior 5
    #[test]
    fn sp005_a_debit_and_a_credit_name_count_without_an_amount_name() {
        let amount = |header| roles(header).map(|roles| roles.amount);
        assert_eq!(
            amount("Data;Descrição;Débito;Crédito"),
            Some(AmountRole::DebitCredit(Some(2), Some(3)))
        );
        assert_eq!(
            amount("Data;Descrição;Débito;Crédito;Valor"),
            Some(AmountRole::Signed(Some(4)))
        );
        assert_eq!(amount("Data;Descrição;Débito"), None);
        assert_eq!(amount("Data;Descrição;Crédito"), None);
        assert_eq!(amount("Descrição;Débito;Crédito"), None);
    }
}
