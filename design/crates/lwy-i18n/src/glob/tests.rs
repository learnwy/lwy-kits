use super::*;

#[test]
fn double_star_spans_any_number_of_segments() {
    assert!(matches("src/**/*.strings.json", "src/a.strings.json"));
    assert!(matches("src/**/*.strings.json", "src/a/b/c.strings.json"));
    assert!(!matches("src/**/*.strings.json", "lib/a.strings.json"));
    assert!(matches("**", "any/path/at/all"));
    assert!(matches("docs/**", "docs/a.md"));
}

#[test]
fn star_and_question_mark_stay_within_one_segment() {
    assert!(matches(
        "packages/*/package.toml",
        "packages/web/package.toml"
    ));
    assert!(!matches(
        "packages/*/package.toml",
        "packages/a/b/package.toml"
    ));
    assert!(matches("a?c.ts", "abc.ts"));
    assert!(!matches("a?c.ts", "ac.ts"));
    assert!(matches("*messages*.ts", "page-messages.ts"));
    assert!(matches("*.*.json", "a.strings.json"));
    assert!(!matches("*.ts", "a.tsx"));
}

#[test]
fn select_keeps_input_order() {
    let files = vec!["b.ts".to_owned(), "a.md".to_owned(), "a.ts".to_owned()];
    assert_eq!(select(&["*.ts".to_owned()], &files), ["b.ts", "a.ts"]);
}
