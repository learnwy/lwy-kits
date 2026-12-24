use super::*;

fn hit(path: &str, key: &str) -> Hit {
    Hit {
        path: path.into(),
        key: key.into(),
        text: "{count} file(s)".into(),
    }
}

#[test]
fn a_letter_then_s_or_es_in_parentheses_is_a_plural_suffix() {
    for text in ["{n} file(s)", "{n} match(es) found", "Pushed branch(es)."] {
        assert!(has_plural_suffix(text), "{text}");
    }
    for text in [
        "{n, plural, one {# file} other {# files}}",
        "Size (s)",
        "(s) alone",
        "Save (es)",
        "files",
    ] {
        assert!(!has_plural_suffix(text), "{text}");
    }
}

#[test]
fn a_hit_outside_the_baseline_fails_and_a_listed_one_passes() {
    let hits = [
        hit("a.strings.json", "count"),
        hit("b.strings.json", "files"),
    ];
    let baseline = parse_baseline("# grandfathered\n\na.strings.json\tcount\n");
    let findings = compare(&hits, &baseline);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, "b.strings.json");
    assert!(findings[0].message.contains("key `files`"));
    let all = parse_baseline("a.strings.json\tcount\nb.strings.json\tfiles\n");
    assert!(compare(&hits, &all).is_empty());
}

#[test]
fn a_stale_baseline_line_fails_so_the_baseline_only_shrinks() {
    let findings = compare(&[], &parse_baseline("a.strings.json\tcount\n"));
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].path, BASELINE);
    assert!(
        findings[0]
            .message
            .contains("no longer a plural-suffix hit")
    );
}
