use super::*;

#[test]
fn empty_tokens_are_refused_and_whitespace_is_trimmed() {
    assert!(ServiceToken::new("").is_none());
    assert!(ServiceToken::new(" \n").is_none());
    let token = ServiceToken::new("secret\n").unwrap();
    assert!(token.matches("secret"));
    assert!(!token.matches("secret\n"));
    assert!(!token.matches("secreT"));
    assert!(!token.matches(""));
}

#[test]
fn debug_never_shows_the_value() {
    let token = ServiceToken::new("hidden-value").unwrap();
    assert!(!format!("{token:?}").contains("hidden-value"));
}

#[test]
fn constant_time_eq_is_byte_equality() {
    assert!(constant_time_eq(b"abc", b"abc"));
    assert!(!constant_time_eq(b"abc", b"abd"));
    assert!(!constant_time_eq(b"abc", b"abcd"));
    assert!(constant_time_eq(b"", b""));
}
