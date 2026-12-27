//! The start-up token (ADR 0010): generated at every start, compared in
//! constant time, never logged.

use std::fmt;
use std::hint::black_box;

use uuid::Uuid;

#[derive(Clone)]
pub struct StartupToken(String);

impl StartupToken {
    /// Two version-4 UUIDs from the operating system's random source, as hex.
    pub fn generate() -> Self {
        StartupToken(format!(
            "{}{}",
            Uuid::new_v4().simple(),
            Uuid::new_v4().simple()
        ))
    }

    /// The token itself. Only for the session files, the text of the window and the
    /// test helper — never for a log.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Whether `text` has the form of a token: 64 lower-case hex digits.
    pub fn is_well_formed(text: &str) -> bool {
        text.len() == 64
            && text
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    }

    pub fn matches(&self, candidate: &str) -> bool {
        constant_time_eq(self.0.as_bytes(), candidate.as_bytes())
    }
}

/// The token must not reach a log through a `{:?}` either.
impl fmt::Debug for StartupToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("StartupToken(<hidden>)")
    }
}

/// Compares every byte whatever the first difference is. The length is not
/// hidden: the length of the token is public.
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right) {
        difference |= black_box(a ^ b);
    }
    black_box(difference) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_slices_match() {
        assert!(constant_time_eq(b"", b""));
        assert!(constant_time_eq(b"abcdef", b"abcdef"));
    }

    #[test]
    fn a_difference_anywhere_is_found() {
        assert!(!constant_time_eq(b"abcdef", b"xbcdef"));
        assert!(!constant_time_eq(b"abcdef", b"abcxef"));
        assert!(!constant_time_eq(b"abcdef", b"abcdex"));
    }

    #[test]
    fn different_lengths_never_match() {
        assert!(!constant_time_eq(b"abc", b"abcd"));
        assert!(!constant_time_eq(b"abcd", b"abc"));
        assert!(!constant_time_eq(b"", b"a"));
    }

    #[test]
    fn a_token_is_two_uuids_in_hex_and_differs_each_time() {
        let first = StartupToken::generate();
        let second = StartupToken::generate();
        assert!(StartupToken::is_well_formed(first.expose()));
        assert!(!StartupToken::is_well_formed(&first.expose()[1..]));
        assert!(!StartupToken::is_well_formed(&"A".repeat(64)));
        assert_ne!(first.expose(), second.expose());
    }

    #[test]
    fn a_token_matches_only_itself() {
        let token = StartupToken::generate();
        let copy = token.expose().to_string();
        assert!(token.matches(&copy));
        assert!(!token.matches(&copy[..63]));
        assert!(!token.matches(""));
        assert!(!token.matches(StartupToken::generate().expose()));
    }

    #[test]
    fn debug_output_hides_the_token() {
        let token = StartupToken::generate();
        let shown = format!("{token:?}");
        assert!(!shown.contains(token.expose()));
    }
}
