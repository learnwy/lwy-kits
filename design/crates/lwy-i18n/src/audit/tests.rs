use super::*;

#[test]
fn hand_written_tables_and_unallowed_fixtures_fail_by_name() {
    for name in [
        "feature.messages.ts",
        "messages.ts",
        "page-messages.tsx",
        "utilities.words.ts",
        "a.fixture.json",
        "lesson.content.md",
    ] {
        assert!(name_problem(name).is_some(), "{name}");
    }
    for name in [
        "feature.strings.ts",
        "messages.md",
        "words.ts",
        "use-messages.rs",
        "a.ts",
    ] {
        assert!(name_problem(name).is_none(), "{name}");
    }
}

#[test]
fn cjk_lines_report_the_first_line_and_the_count() {
    assert_eq!(cjk_lines("a\nb 中\nc\n（d）\n"), Some((2, 2)));
    assert_eq!(cjk_lines("plain\n"), None);
}
