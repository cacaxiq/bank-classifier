use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// The form in which descriptions, rule texts and names are compared: without
/// accents, in lower case, with every run of white space as one space and
/// none at the ends.
pub fn normalize(text: &str) -> String {
    let folded: String = text
        .nfd()
        .flat_map(char::to_lowercase)
        .filter(|character| !is_combining_mark(*character))
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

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
