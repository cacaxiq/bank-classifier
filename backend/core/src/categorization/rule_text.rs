use thiserror::Error;

use super::rule::Rule;
use crate::shared::{normalize, without_invisible};

/// The text of a rule: without characters that show nothing, without spaces
/// around it and with repeated spaces reduced to one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleText {
    text: String,
    normalized: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleTextInvalid {
    #[error("the text of a rule has at least {} characters", Rule::MIN_TEXT_LENGTH)]
    TooShort,
    #[error("the text of a rule has at most {} characters", Rule::MAX_TEXT_LENGTH)]
    TooLong,
    /// No description has one, so the rule could never apply.
    #[error("the text of a rule has no control characters")]
    ControlCharacter,
    /// It names nothing, and could be in any description.
    #[error("the text of a rule has a letter or a digit")]
    OnlyPunctuation,
}

impl RuleText {
    pub fn new(text: &str) -> Result<Self, RuleTextInvalid> {
        let text = without_invisible(text);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let normalized = normalize(&text);
        if normalized.chars().count() < Rule::MIN_TEXT_LENGTH {
            return Err(RuleTextInvalid::TooShort);
        }
        let is_too_long = |text: &str| text.chars().count() > Rule::MAX_TEXT_LENGTH;
        if is_too_long(&text) || is_too_long(&normalized) {
            return Err(RuleTextInvalid::TooLong);
        }
        if text.chars().any(char::is_control) {
            return Err(RuleTextInvalid::ControlCharacter);
        }
        if !text.chars().any(char::is_alphanumeric) {
            return Err(RuleTextInvalid::OnlyPunctuation);
        }
        Ok(RuleText { text, normalized })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The form that is looked for in the normalized descriptions.
    pub fn normalized(&self) -> &str {
        &self.normalized
    }
}

/// The text to propose for a rule: the part of a description that names the
/// place, without the card number, reference or date that changes from one
/// movement to the next (SP-006, Behavior 1a). It is always found, unbroken,
/// in the description, but for the characters that show nothing, which it
/// loses. It can be too short for a rule.
///
/// The name is the first part without digits, after the operation, that has
/// enough letters. When there is none, or it is so short that it would be
/// inside other words ("BAR" in "BARBEARIA"), the whole description is
/// proposed: a rule that takes too little can be followed by another, and one
/// that takes too much wins over every later one.
pub fn rule_text_of(description: &str) -> String {
    let description = without_invisible(description);
    let text = after_operation(&description)
        .split(|character: char| character.is_ascii_digit())
        .find(|part| letters(part) >= MIN_LETTERS_OF_A_NAME)
        .filter(|name| letters(name) >= MIN_LETTERS_ALONE)
        .map_or(description.as_str(), |name| {
            name.trim_matches(|character: char| !character.is_alphanumeric())
        });
    let cut: String = text.chars().take(Rule::MAX_TEXT_LENGTH).collect();
    cut.trim().to_string()
}

/// Fewer are a code or an abbreviation, and the name may come after.
const MIN_LETTERS_OF_A_NAME: usize = 3;
/// Fewer are easily found inside other words.
const MIN_LETTERS_ALONE: usize = 4;
/// Fewer can be part of a name: the number of a shop.
const MIN_DIGITS_OF_A_REFERENCE: usize = 4;

fn letters(text: &str) -> usize {
    text.chars().filter(|one| one.is_alphabetic()).count()
}

/// What follows the first number that is long enough for a card number, a
/// reference or a date; what comes before it is the operation. Otherwise
/// everything. Digits that have no letter between them are one number
/// ("12/03/2026").
fn after_operation(description: &str) -> &str {
    let mut rest = description;
    while let Some(first_digit) = rest.find(|one: char| one.is_ascii_digit()) {
        let number = &rest[first_digit..];
        let end = number.find(char::is_alphabetic).unwrap_or(number.len());
        let digits = number[..end].chars().filter(char::is_ascii_digit).count();
        rest = &number[end..];
        if digits >= MIN_DIGITS_OF_A_REFERENCE {
            return rest;
        }
    }
    description
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_has_3_to_100_normalized_characters() {
        let limits = [("abc", true), ("é a", true), (&"ã".repeat(100), true)];
        for (text, is_accepted) in limits {
            assert_eq!(RuleText::new(text).is_ok(), is_accepted, "{text:?}");
        }
        let invisible = [
            "\u{200B}\u{200B}\u{200B}",
            "\u{3164}\u{3164}\u{3164}",
            "a\u{200B}b",
        ];
        for text in ["", "  ", "ab", " a  ", "ab\u{301}"]
            .into_iter()
            .chain(invisible)
        {
            assert_eq!(RuleText::new(text), Err(RuleTextInvalid::TooShort));
        }
        // The second has three normalized characters and is long all the same.
        for text in ["a".repeat(101), format!("abc{}", "\u{301}".repeat(98))] {
            assert_eq!(RuleText::new(&text), Err(RuleTextInvalid::TooLong));
        }
        let control = RuleText::new("LO\0JA");
        assert_eq!(control, Err(RuleTextInvalid::ControlCharacter));
        for text in ["...", "´^~", "- / -"] {
            let refused = Err(RuleTextInvalid::OnlyPunctuation);
            assert_eq!(RuleText::new(text), refused, "{text:?}");
        }
        for text in ["..a", "1--"] {
            assert!(RuleText::new(text).is_ok(), "{text:?}");
        }
    }

    #[test]
    fn the_rule_text_is_the_part_that_names_the_place() {
        for (description, expected) in [
            ("COMPRA 4821 GINASIO FITUP PORTO", "GINASIO FITUP PORTO"),
            ("PAG BXVAL- 0000 VIAVERDE", "VIAVERDE"),
            ("LEV ATM 0000 RUA INVENTADA", "RUA INVENTADA"),
            ("CAFE CENTRAL", "CAFE CENTRAL"),
            ("12345", "12345"),
            // The operation can have any number of words, and a date or a
            // reference in parts is one number.
            ("PAGAMENTO DE SERVICOS 21234 EDP COMERCIAL", "EDP COMERCIAL"),
            ("PAG SERV 20151 / 123 456 VODAFONE", "VODAFONE"),
            ("TRANSFERENCIA 48211 LOJA", "LOJA"),
            // A short number before the long one is part of the operation.
            ("COMPRA 3D SECURE 4821 ZARA PORTO", "ZARA PORTO"),
            ("PAG 2 VIA 20151 EDP COMERCIAL", "EDP COMERCIAL"),
            ("COMPRA 12/03 LOJA INVENTADA", "LOJA INVENTADA"),
            ("4821 LOJA", "LOJA"),
            // A code of one or two letters is no name.
            ("COMPRA 4821 AB 1234 LOJA", "LOJA"),
            // The number of a shop: the name comes before it, not the city.
            ("LOJA CENTRAL 12 LISBOA", "LOJA CENTRAL"),
            ("COMPRA 4821 LIDL 123 PORTO", "LIDL"),
            // Punctuation at the ends goes, inside it stays.
            ("COMPRA 4821 *UBER *EATS - 12/03", "UBER *EATS"),
            // Only something short is left: all is kept, the city included.
            ("COMPRA 4821 BAR 12", "COMPRA 4821 BAR 12"),
            ("COMPRA 4821 BAR 12 PORTO", "COMPRA 4821 BAR 12 PORTO"),
            ("TRF MB WAY 000 000 000 ANA", "TRF MB WAY 000 000 000 ANA"),
            ("DEBITO DIRETO 0012345 NOS", "DEBITO DIRETO 0012345 NOS"),
            ("COMPRA 4821 BP 123", "COMPRA 4821 BP 123"),
            // Only the operation is left.
            ("COMPRA 4821", "COMPRA 4821"),
            ("PAG SERV 20151 / 123", "PAG SERV 20151 / 123"),
            ("AB 12 C-D 34", "AB 12 C-D 34"),
            ("12", "12"),
            ("", ""),
            // What shows nothing is neither in the text nor in the way.
            ("COMPRA 48\u{200B}21 LO\u{200B}JA\u{202E}", "LOJA"),
        ] {
            assert_eq!(rule_text_of(description), expected, "{description:?}");
        }
    }

    #[test]
    fn the_rule_text_has_at_most_100_characters_and_no_space_at_the_end() {
        let long = format!("COMPRA 4821 {} {}", "ã".repeat(99), "b".repeat(200));
        assert_eq!(rule_text_of(&long), "ã".repeat(99));
        assert_eq!(rule_text_of(&"1".repeat(300)), "1".repeat(100));
    }

    // SP-006, Behavior 1a: the rule matches the transaction it came from.
    #[test]
    fn the_rule_text_is_always_in_the_description() {
        const CHARACTERS: &[char] = &[
            'A', 'b', 'Ç', 'ã', 'İ', 'ß', '\u{301}', '\u{200B}', ' ', ' ', '0', '4', '9', '-', '*',
            '/', '.',
        ];
        let mut state = 1_u64;
        for _ in 0..20_000 {
            let mut next = |limit: usize| {
                state = state.wrapping_mul(6_364_136_223_846_793_005) + 1;
                (state >> 33) as usize % limit
            };
            let length = next(40);
            let written: String = (0..length)
                .map(|_| CHARACTERS[next(CHARACTERS.len())])
                .collect();
            // As the import keeps it.
            let description = written.split_whitespace().collect::<Vec<_>>().join(" ");
            let text = rule_text_of(&description);
            let visible = without_invisible(&description);
            assert!(visible.contains(&text), "{description:?}");
            assert!(normalize(&description).contains(&normalize(&text)));
        }
    }

    #[test]
    fn a_text_is_kept_as_written_without_the_extra_spaces() {
        let text = RuleText::new("  Ginásio \t FITUP\n").unwrap();
        assert_eq!(text.as_str(), "Ginásio FITUP");
        assert_eq!(text.normalized(), "ginasio fitup");
        let text = RuleText::new("\u{202A}LO\u{200B}JA \u{200B} AZUL").unwrap();
        assert_eq!(text.as_str(), "LOJA AZUL");
        // Counted without them.
        let longest = format!("{}\u{200B}", "a".repeat(100));
        assert!(RuleText::new(&longest).is_ok());
    }
}
