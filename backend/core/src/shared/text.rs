use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// The form in which descriptions, rule texts and names are compared: without
/// accents and characters that show nothing, in lower case, with every run of
/// white space as one space and none at the ends.
pub fn normalize(text: &str) -> String {
    let folded: String = text
        .chars()
        .filter(|character| !is_invisible(*character))
        .nfd()
        .flat_map(char::to_lowercase)
        .filter(|character| !is_combining_mark(*character))
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A name as the person sees it: without the characters that show nothing or
/// change the direction of the text, on one line, with every run of white
/// space as one space and none at the ends. Cleaned and not refused, because
/// nobody can see what they would be told to remove.
pub fn clean_name(text: &str) -> String {
    let visible: String = without_invisible(text)
        .chars()
        .map(|character| {
            if breaks_line(character) {
                ' '
            } else {
                character
            }
        })
        .collect();
    visible.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Without the characters that show nothing or change the direction of the
/// text. Control characters stay.
pub fn without_invisible(text: &str) -> String {
    text.chars()
        .filter(|character| !is_invisible(*character))
        .collect()
}

/// Control characters, tab and line break included, and the two separators.
fn breaks_line(character: char) -> bool {
    character.is_control() || matches!(character, '\u{2028}' | '\u{2029}')
}

fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{AD}'
            | '\u{61C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // SP-015/TC-8
    #[test]
    fn sp015_tc8_what_shows_nothing_is_removed_from_a_name() {
        for invisible in [
            '\u{AD}',
            '\u{61C}',
            '\u{115F}',
            '\u{1160}',
            '\u{180E}',
            '\u{200B}',
            '\u{200D}',
            '\u{200F}',
            '\u{202A}',
            '\u{202E}',
            '\u{2060}',
            '\u{206F}',
            '\u{2800}',
            '\u{3164}',
            '\u{FEFF}',
            '\u{FFA0}',
            '\u{FFF9}',
            '\u{FFFB}',
            '\u{1BCA0}',
            '\u{1BCA3}',
            '\u{1D173}',
            '\u{1D17A}',
            '\u{E0000}',
            '\u{E0041}',
            '\u{E0FFF}',
        ] {
            let name = format!("{invisible}Con{invisible}ta {invisible} CGD{invisible}");
            assert_eq!(clean_name(&name), "Conta CGD", "{invisible:?}");
            assert_eq!(clean_name(&invisible.to_string()), "", "{invisible:?}");
        }
    }

    // SP-015/TC-8
    #[test]
    fn sp015_tc8_what_breaks_a_line_becomes_one_space() {
        for space in [
            "\n", "\r\n", "\t", "\0", "\u{1B}", "\u{7F}", "\u{85}", "\u{9F}", "\u{2028}",
            "\u{2029}", "\u{A0}", "   ",
        ] {
            let name = format!("{space}Conta{space}{space}CGD{space}");
            assert_eq!(clean_name(&name), "Conta CGD", "{space:?}");
        }
    }

    // SP-015/TC-8
    #[test]
    fn sp015_tc8_what_can_be_seen_stays() {
        for name in [
            "Conta à ordem do João",
            "Conta a\u{300} ordem",
            "Cartão nº 2 (férias) – 50 %",
            "🏦 Poupança",
            "Счёт 銀行",
        ] {
            assert_eq!(clean_name(name), name);
        }
        // Joined by U+200D: split into its parts, which is accepted.
        assert_eq!(clean_name("👩\u{200D}💻"), "👩💻");
    }

    #[test]
    fn accents_case_and_spaces_are_folded() {
        assert_eq!(normalize("  FARMÁCIA   São João "), "farmacia sao joao");
        assert_eq!(
            normalize("Prestações\u{a0}\tE\nCRÉDITOS"),
            "prestacoes e creditos"
        );
        assert_eq!(normalize("UBER *EATS"), "uber *eats");
        assert_eq!(normalize(" \u{301} "), "");
        assert_eq!(normalize(""), "");
    }

    // SP-010/TC-6
    #[test]
    fn sp010_tc6_what_shows_nothing_takes_no_part_in_a_comparison() {
        let written = "\u{202E}FAR\u{200B}MA\u{AD}CIA \u{2060} SA\u{200D}\u{303}O\u{FEFF}";
        assert_eq!(normalize(written), "farmacia sao");
        assert_eq!(normalize("\u{200B}\u{3164}"), "");
        assert_eq!(without_invisible("a\u{200B}\t\u{0}b"), "a\t\u{0}b");
    }

    #[test]
    fn composed_and_decomposed_text_are_the_same() {
        assert_eq!(normalize("caf\u{e9}"), normalize("cafe\u{301}"));
    }

    #[test]
    fn normalizing_again_changes_nothing() {
        for text in [
            "  FARMÁCIA   São João ",
            "İstanbul",
            "Straße ÅNGSTRÖM",
            "ﬁm",
        ] {
            let once = normalize(text);
            assert_eq!(normalize(&once), once, "{text:?}");
        }
    }
}
