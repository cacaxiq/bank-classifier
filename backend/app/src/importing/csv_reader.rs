//! The CSV adapter of `StatementReader` (SP-003, Behaviors 2 and 3).

use bank_classifier_core::importing::{Lines, StatementLine, StatementReader, StatementUnreadable};
use csv::{ReaderBuilder, StringRecord, Terminator};

use super::text_encoding::decode;
use crate::platform::settings::StatementLimits;

/// In the order they are tried (SP-005, Behavior 6). A comma comes last: it is
/// also the decimal mark.
const SEPARATORS: [char; 3] = [';', '\t', ','];
/// Added after every line. Decoded text has no such character, so it comes
/// back as a field of its own unless a quote was left open.
const END_OF_LINE: &str = "\u{1}";

pub struct CsvReader {
    pub limits: StatementLimits,
}

impl StatementReader for CsvReader {
    fn read<'a>(
        &'a self,
        file: &'a [u8],
    ) -> Result<Box<dyn Iterator<Item = Lines> + 'a>, StatementUnreadable> {
        let text = decode(file)?;
        let readings = SEPARATORS.into_iter();
        Ok(Box::new(
            readings.map(move |separator| self.read_with(separator, &text)),
        ))
    }
}

impl CsvReader {
    fn read_with(&self, separator: char, text: &str) -> Lines {
        // A line break at the end of the file starts no line.
        let text = text.strip_suffix('\n').unwrap_or(text);
        let mut lines = Vec::new();
        for (index, line) in text.split('\n').enumerate() {
            if index >= self.limits.lines {
                return Err(StatementUnreadable::TooManyLines);
            }
            let fields = self.read_line(line.strip_suffix('\r').unwrap_or(line), separator)?;
            if fields.iter().any(|field| !field.is_empty()) {
                lines.push(StatementLine {
                    number: u32::try_from(index + 1)
                        .map_err(|_| StatementUnreadable::TooManyLines)?,
                    fields,
                    numbers: Vec::new(),
                    separator: Some(separator),
                });
            }
        }
        Ok(lines)
    }

    /// Each line is read by itself, so a stray quote cannot swallow the lines
    /// after it.
    fn read_line(&self, line: &str, separator: char) -> Result<Vec<String>, StatementUnreadable> {
        let record = match cut(line, separator, true)? {
            Some(record) => record,
            // A quote was left open: here quotes are only characters.
            None => cut(line, separator, false)?.ok_or(StatementUnreadable::LineUnreadable)?,
        };
        let count = record.len() - 1;
        if count > self.limits.fields {
            return Err(StatementUnreadable::TooManyFields);
        }
        record
            .iter()
            .take(count)
            .map(|field| {
                if field.chars().count() > self.limits.characters {
                    return Err(StatementUnreadable::FieldTooLong);
                }
                Ok(field.trim().to_string())
            })
            .collect()
    }
}

/// The fields of a line and the mark of its end, or nothing when a quote was
/// left open.
fn cut(
    line: &str,
    separator: char,
    quoting: bool,
) -> Result<Option<StringRecord>, StatementUnreadable> {
    let ended = format!("{line}{separator}{END_OF_LINE}");
    let mut reader = ReaderBuilder::new()
        .delimiter(separator as u8)
        .has_headers(false)
        .flexible(true)
        .quoting(quoting)
        // A carriage return inside a line is not the end of it.
        .terminator(Terminator::Any(b'\n'))
        .buffer_capacity(ended.len())
        .from_reader(ended.as_bytes());
    let mut record = StringRecord::new();
    // The message of the library may quote the line, so it goes nowhere.
    let found = reader
        .read_record(&mut record)
        .map_err(|_| StatementUnreadable::LineUnreadable)?;
    let is_closed = found && record.iter().next_back() == Some(END_OF_LINE);
    Ok(is_closed.then_some(record))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::statements::{Statement, TEXT_ENCODINGS};

    fn read_with(limits: StatementLimits, text: &str) -> Result<Vec<Line>, StatementUnreadable> {
        let lines = CsvReader { limits }
            .read(text.as_bytes())?
            .next()
            .unwrap()?;
        Ok(lines
            .into_iter()
            .map(|line| (line.number, line.fields))
            .collect())
    }

    type Line = (u32, Vec<String>);

    fn read(text: &str) -> Vec<Line> {
        read_with(StatementLimits::default(), text).unwrap()
    }

    fn fields(line: &str) -> Vec<String> {
        read(line).remove(0).1
    }

    #[test]
    fn lines_keep_the_number_an_editor_shows() {
        let expected = [
            (1, vec!["a".to_string(), "b".to_string()]),
            (4, vec!["c".to_string(), String::new()]),
        ];
        assert_eq!(read("a;b\r\n\r\n ; ;\r\nc;\r\n"), expected);
        assert_eq!(read("a;b\n\n;;\nc;"), expected);
        assert!(read("\n\n").is_empty());
    }

    #[test]
    fn fields_are_trimmed_and_may_be_quoted() {
        assert_eq!(fields(" a ;\t b\u{a0}; c d "), ["a", "b", "c d"]);
        assert_eq!(
            fields(r#""a;b";"say ""hi""";c"#),
            ["a;b", r#"say "hi""#, "c"]
        );
        assert_eq!(fields(r#"5" pipe;x"#), [r#"5" pipe"#, "x"]);
        // Inert text, whatever it starts with.
        assert_eq!(fields("=1+1;+2;-3;@x"), ["=1+1", "+2", "-3", "@x"]);
        assert_eq!(fields("a\rb;c"), ["a\rb", "c"]);
    }

    // S-002/AC-8 (reading)
    #[test]
    fn s002_ac8_the_text_is_cut_with_each_separator_outside_quotes() {
        let reader = CsvReader {
            limits: StatementLimits::default(),
        };
        let text = "a;b\tc,\"d,e\"";
        let readings = reader.read(text.as_bytes()).unwrap();
        let fields: Vec<_> = readings
            .map(|lines| lines.unwrap().remove(0).fields)
            .collect();
        assert_eq!(fields[0], ["a", "b\tc,\"d,e\""]);
        assert_eq!(fields[1], ["a;b", "c,\"d,e\""]);
        assert_eq!(fields[2], ["a;b\tc", "d,e"]);
    }

    // SP-003/TC-7 (reading)
    #[test]
    fn sp003_tc7_a_lone_quote_spoils_no_line() {
        let lines = read("x;\"LOJA;1.00\ny;LOJA;2.00\n\"z;LOJA;3.00\nw;LOJA;\"4.00");
        let texts: Vec<_> = lines.iter().map(|(_, fields)| fields.join("|")).collect();
        assert_eq!(
            texts,
            [
                "x|\"LOJA|1.00",
                "y|LOJA|2.00",
                "\"z|LOJA|3.00",
                "w|LOJA|\"4.00"
            ]
        );
    }

    #[test]
    fn a_file_over_a_limit_is_refused() {
        let limits = StatementLimits {
            lines: 3,
            fields: 4,
            characters: 5,
            ..StatementLimits::default()
        };
        let read = |text: &str| read_with(limits, text).map(|lines| lines.len());
        assert_eq!(read("a\nb\nc\n"), Ok(3));
        assert_eq!(read("a\nb\nc\nd"), Err(StatementUnreadable::TooManyLines));
        assert_eq!(read("a\n\n\n\n"), Err(StatementUnreadable::TooManyLines));
        assert_eq!(read("a;b;c;d"), Ok(1));
        assert_eq!(read("a;b;c;d;"), Err(StatementUnreadable::TooManyFields));
        assert_eq!(read("ááááá;b"), Ok(1));
        assert_eq!(read("áááááá;b"), Err(StatementUnreadable::FieldTooLong));
    }

    #[test]
    fn a_file_that_is_no_text_is_refused_with_its_reason() {
        let read = |file: &[u8]| {
            CsvReader {
                limits: StatementLimits::default(),
            }
            .read(file)
            .map(|_| ())
            .err()
        };
        assert_eq!(read(b""), Some(StatementUnreadable::Empty));
        assert_eq!(read(b"<html>"), Some(StatementUnreadable::Markup));
        assert_eq!(read(b"\x89PNG\0"), Some(StatementUnreadable::NotText));
        assert_eq!(read(b"\xEF\xBB\xBF"), None, "a mark and nothing else");
    }

    // S-001/AC-12 (reading)
    #[test]
    fn s001_ac12_the_structure_of_the_real_export_is_read_in_every_encoding() {
        let statement = Statement::checking().movement("05-03-2026", "CAFÉ  A ", -123);
        let reader = CsvReader {
            limits: StatementLimits::default(),
        };
        for encoding in TEXT_ENCODINGS {
            let file = statement.bytes(encoding);
            let lines = reader.read(&file).unwrap().next().unwrap().unwrap();
            let numbers: Vec<_> = lines.iter().map(|line| line.number).collect();
            assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 17]);
            assert_eq!(lines[12].fields[2], "CAFÉ  A");
            assert_eq!(lines[12].fields.len(), 6);
        }
    }
}
