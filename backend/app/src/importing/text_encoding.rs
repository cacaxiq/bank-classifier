//! From the bytes of a file to text (SP-003, Behavior 2; ADR 0014). Decided
//! from the content, never from the name of the file.

use bank_classifier_core::importing::StatementUnreadable;
use encoding_rs::{Encoding, UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1252};

pub fn decode(file: &[u8]) -> Result<String, StatementUnreadable> {
    if file.is_empty() {
        return Err(StatementUnreadable::Empty);
    }
    let (encoding, content) = choose(file).ok_or(StatementUnreadable::NotText)?;
    let text = encoding
        .decode_without_bom_handling_and_without_replacement(content)
        .ok_or(StatementUnreadable::NotText)?;
    let is_text = !text
        .chars()
        .any(|character| character.is_control() && !"\t\r\n".contains(character));
    if !is_text {
        return Err(StatementUnreadable::NotText);
    }
    // A web page saved with the name of an Excel file, or XML.
    if text.trim_start().starts_with('<') {
        return Err(StatementUnreadable::Markup);
    }
    Ok(text.into_owned())
}

/// The encoding, and the content without the mark that told it.
fn choose(file: &[u8]) -> Option<(&'static Encoding, &[u8])> {
    if let Some((encoding, length)) = Encoding::for_bom(file) {
        return Some((encoding, &file[length..]));
    }
    let encoding = if !file.contains(&0) {
        // Text in these two encodings never has a zero byte, and a statement
        // in UTF-16 always does.
        if std::str::from_utf8(file).is_ok() {
            UTF_8
        } else {
            WINDOWS_1252
        }
    } else {
        choose_utf16(file)?
    };
    Some((encoding, file))
}

/// The byte order, by the side the zero bytes are on.
fn choose_utf16(file: &[u8]) -> Option<&'static Encoding> {
    if !file.len().is_multiple_of(2) {
        return None;
    }
    let (pairs, _) = file.as_chunks::<2>();
    let zeros = |side: usize| pairs.iter().filter(|pair| pair[side] == 0).count();
    let (first, second) = (zeros(0), zeros(1));
    let most = |count: usize| count * 2 >= pairs.len();
    let almost_none = |count: usize| count * 100 <= pairs.len();
    if most(second) && almost_none(first) {
        Some(UTF_16LE)
    } else if most(first) && almost_none(second) {
        Some(UTF_16BE)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::statements::{
        encode, Pseudorandom, Statement, TextEncoding, TEXT_ENCODINGS,
    };

    fn not_text(file: &[u8]) -> bool {
        decode(file) == Err(StatementUnreadable::NotText)
    }

    // SP-003/TC-3, S-001/AC-9
    #[test]
    fn sp003_tc3_the_seven_forms_give_the_same_text() {
        let statement = Statement::checking()
            .movement("05-03-2026", "FARMÁCIA SÃO JOÃO", -1_050)
            .movement("04-03-2026", "ORDENADO INVENTADO €", 100_000);
        for encoding in TEXT_ENCODINGS {
            let text = decode(&statement.bytes(encoding)).unwrap();
            assert!(text == statement.text(), "{encoding:?}");
        }
    }

    #[test]
    fn what_is_no_text_is_refused() {
        assert_eq!(decode(b""), Err(StatementUnreadable::Empty));
        assert!(not_text(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        assert!(not_text(b"a;b\0;c"));
        assert!(not_text(b"a;b\x07;c"));
        // A byte Windows-1252 does not define, and a mark that lies.
        assert!(not_text(b"a;\x81;c"));
        assert!(not_text(b"\xEF\xBB\xBFa;\xE9;c"));
        assert!(not_text(b"\xFF\xFEa"));
        // Half of a surrogate pair.
        assert!(not_text(b"\xFF\xFEa\0\x00\xD8b\0"));
    }

    // SP-005/TC-11 (reading)
    #[test]
    fn sp005_tc11_a_web_page_or_xml_is_no_statement() {
        let page = "<html><table><tr><td>Data</td></tr></table></html>";
        for text in [page, "\r\n  <?xml version=\"1.0\"?><Workbook/>", "<a>"] {
            for encoding in TEXT_ENCODINGS {
                let found = decode(&encode(text, encoding));
                assert_eq!(found, Err(StatementUnreadable::Markup), "{encoding:?}");
            }
        }
        assert!(decode(b"a;<b>;c").is_ok());
    }

    // SP-003/TC-3
    #[test]
    fn sp003_tc3_a_broken_utf16_is_refused() {
        let statement = Statement::checking().movement("05-03-2026", "LOJA", -100);
        for encoding in [
            TextEncoding::Utf16Le,
            TextEncoding::Utf16LeMarked,
            TextEncoding::Utf16Be,
            TextEncoding::Utf16BeMarked,
        ] {
            let mut cut = statement.bytes(encoding);
            cut.pop();
            assert!(not_text(&cut), "{encoding:?}");
        }
        let little = statement.bytes(TextEncoding::Utf16Le);
        let big = statement.bytes(TextEncoding::Utf16Be);
        assert!(not_text(&[&little[..], &big[..]].concat()));
        assert!(not_text(&[&big[..], &little[..]].concat()));
    }

    #[test]
    fn a_property_no_other_text_is_read_as_utf16() {
        let mut random = Pseudorandom::new(1);
        for _ in 0..3_000 {
            let length = 1 + random.below(60);
            let text: String = (0..length)
                .map(|_| random.pick("aZ09;,.-/ \r\n\"áãçÉ€œ"))
                .collect();
            assert_eq!(decode(text.as_bytes()).as_deref(), Ok(text.as_str()));

            let (windows, _, unmappable) = WINDOWS_1252.encode(&text);
            assert!(!unmappable);
            // Some of these bytes may also be valid UTF-8, which wins.
            let expected = std::str::from_utf8(&windows).unwrap_or(&text);
            assert_eq!(decode(&windows).as_deref(), Ok(expected));
        }
    }

    #[test]
    fn a_property_random_bytes_with_zeros_are_never_text() {
        let mut random = Pseudorandom::new(2);
        for _ in 0..3_000 {
            let length = 64 + random.below(200);
            let mut file: Vec<u8> = (0..length).map(|_| random.below(256) as u8).collect();
            file[2] = b'x';
            file[10] = 0;
            assert!(decode(&file).is_err());
        }
    }
}
