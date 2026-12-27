const MAX_LENGTH: usize = 255;

/// The name of a statement file as it is kept: without folders and control
/// characters, at most 255 characters.
pub fn clean_file_name(sent: &str) -> String {
    let base = sent.rsplit(['/', '\\']).next().unwrap_or_default();
    base.chars()
        .filter(|character| !character.is_control())
        .take(MAX_LENGTH)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_name_is_reduced_to_its_base_name() {
        for (sent, kept) in [
            ("extrato.csv", "extrato.csv"),
            ("Março 2026.csv", "Março 2026.csv"),
            ("/home/someone/extrato.csv", "extrato.csv"),
            ("C:\\Users\\someone\\extrato.csv", "extrato.csv"),
            ("../../etc\\extrato.csv", "extrato.csv"),
            ("ex\ttra\r\nto\u{0}\u{85}.csv", "extrato.csv"),
            ("folder/", ""),
            ("", ""),
        ] {
            assert_eq!(clean_file_name(sent), kept, "{sent:?}");
        }
    }

    #[test]
    fn a_long_file_name_is_cut_by_characters() {
        assert_eq!(clean_file_name(&"ã".repeat(300)), "ã".repeat(255));
    }
}
