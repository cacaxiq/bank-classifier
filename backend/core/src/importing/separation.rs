//! Which of the ways to cut a text into fields is the one of the file (SP-005,
//! Behavior 6).

use super::column_names::ColumnNames;
use super::statement::{Lines, StatementLine, StatementUnreadable};
use super::table::{find_header, is_header_known};

/// The lines below the header that tell whether its separator is the right one.
const LINES_COMPARED: usize = 20;

/// The first reading with a header whose names are all known. When none has
/// one, the reading whose header has most fields, among those with as many in
/// most of the lines below it. When none has a header, the one that tells best
/// why.
pub(super) fn choose_reading(readings: impl Iterator<Item = Lines>, names: &ColumnNames) -> Lines {
    let mut best: Option<(Merit, Lines)> = None;
    for reading in readings {
        let merit = match &reading {
            Err(_) => Merit::Refused,
            Ok(lines) => match find_header(lines, names) {
                Ok(header) if is_header_known(lines, header, names) => return reading,
                Ok(header) => Merit::of(lines, header),
                Err(StatementUnreadable::HeaderMissing) => Merit::WithoutHeader,
                Err(_) => Merit::WithoutTable,
            },
        };
        // Of two as good, the first.
        if best.as_ref().is_none_or(|(other, _)| merit > *other) {
            best = Some((merit, reading));
        }
    }
    best.map_or(Err(StatementUnreadable::TableNotFound), |(_, reading)| {
        reading
    })
}

/// From the worst to the best. A limit that was passed is told before a table
/// that is missing in the other readings.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Merit {
    WithoutTable,
    WithoutHeader,
    Refused,
    WithHeader { is_regular: bool, fields: usize },
}

impl Merit {
    fn of(lines: &[StatementLine], header: usize) -> Self {
        let fields = lines[header].fields.len();
        let below = lines[header + 1..].iter().take(LINES_COMPARED);
        let (count, equal) = below.fold((0, 0), |(count, equal), line| {
            (count + 1, equal + usize::from(line.fields.len() == fields))
        });
        Merit::WithHeader {
            is_regular: equal * 2 > count,
            fields,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> ColumnNames {
        let list = |name: &str| vec![name.to_string()];
        ColumnNames {
            date: list("data"),
            description: list("descricao"),
            amount: list("montante"),
            debit: list("debito"),
            credit: list("credito"),
        }
    }

    fn cut(text: &str, separator: char) -> Lines {
        let lines = (1..).zip(text.lines()).map(|(number, line)| StatementLine {
            number,
            fields: line.split(separator).map(str::to_string).collect(),
            numbers: Vec::new(),
            separator: Some(separator),
        });
        Ok(lines.collect())
    }

    /// The number of fields of the first line, in the reading chosen.
    fn chosen(text: &str) -> Result<usize, StatementUnreadable> {
        let readings = [';', '\t', ','].map(|separator| cut(text, separator));
        choose_reading(readings.into_iter(), &names()).map(|lines| lines[0].fields.len())
    }

    // S-002/AC-8 (reading)
    #[test]
    fn s002_ac8_known_names_tell_the_separator() {
        assert_eq!(chosen("Data;Descrição;Montante\n1;2;3"), Ok(3));
        assert_eq!(chosen("Data\tDescrição\tMontante\n1\t2\t3"), Ok(3));
        assert_eq!(chosen("Data,Descrição,Montante\n1,2,3"), Ok(3));
        assert_eq!(chosen("Data,Descrição,Débito,Crédito\n1,2,3,"), Ok(4));
        // Also when another separator gives more fields.
        let more = "Data;Descrição;Montante;n,p,q,r,s\n\
                    05-03-2026;x;1.00;,06-03-2026,2.00,z,w";
        assert_eq!(chosen(more), Ok(4));
    }

    // S-002/AC-8 (reading)
    #[test]
    fn s002_ac8_without_known_names_the_most_regular_reading_is_chosen() {
        let row = "05-03-2026;LOJA, SUL;-1,00";
        assert_eq!(chosen(&format!("Dia;Texto;Quantia\n{row}")), Ok(3));
        assert_eq!(chosen("Dia\tTexto\tQuantia\n05-03-2026\tLOJA\t1.00"), Ok(3));
        assert_eq!(
            chosen("Dia,Texto,Quantia,Nota\n05-03-2026,LOJA,1.00,x"),
            Ok(4)
        );
        // As many fields in most of the lines below counts more than many.
        let header = "Dia;Texto;Quantia,a,b,c";
        let comma = "x;y;z,05-03-2026,LOJA,1.00,d,e,f";
        let regular = format!("{header}\n{row}\n{row}\n{row}\n{comma}");
        assert_eq!(chosen(&regular), Ok(3));
        // A tie: the first separator.
        let both = "a;b;c,d,e\n05-03-2026;LOJA;1.00,02-03-2026,2.00";
        assert_eq!(chosen(both), Ok(3));
    }

    #[test]
    fn a_file_without_a_table_is_told_with_the_reason_that_helps() {
        // Left to whoever looks for the table in it: the first reading.
        assert_eq!(chosen("only text;1"), Ok(2));
        assert_eq!(
            chosen("05-03-2026,CAFE,-1.20\n06-03-2026,CAFE,-1.20"),
            Ok(3)
        );
        let with = |first: Lines, text: &str| {
            let readings = [first, cut(text, ',')].into_iter();
            choose_reading(readings, &names()).map(|lines| lines.len())
        };
        // A limit passed in one reading does not refuse another that is good.
        let too_many = || Err(StatementUnreadable::TooManyFields);
        assert_eq!(with(too_many(), "Data,Descrição,Montante\n1,2,3"), Ok(2));
        assert_eq!(
            with(too_many(), "05-03-2026,CAFE,-1.20"),
            Err(StatementUnreadable::TooManyFields)
        );
        assert_eq!(
            with(too_many(), "x"),
            Err(StatementUnreadable::TooManyFields)
        );
    }
}
