use super::*;

#[test]
fn comments_production_text_and_allowlists() {
    let hits = lines_where("a 0o600\n// 0o600\n\nb 0o600\n", "x.rs", |c, _| {
        c.contains("0o600")
    });
    assert_eq!(hits, vec!["x.rs:1: a 0o600", "x.rs:4: b 0o600"]);
    assert_eq!(production_text("a\n#[cfg(test)]\nb\n"), "a");
    assert!(is_test_path("source/x/tests/a.rs") && is_test_path("src/a_tests.rs"));
    assert!(!is_test_path("source/x/src/a.rs"));
    let file = SourceFile {
        rel: "source/a/src/lib.rs".into(),
        text: "fn f() {}\n#[cfg(test)]\nmod tests {}\n".into(),
    };
    assert_eq!(test_start(&file), Some(1));
    assert!(covered("source/lwy-git/", "source/lwy-git/src/runner.rs"));
    assert!(!covered("source/a.rs", "source/a.rs.bak"));
}

#[test]
fn markers_need_a_comment_and_a_reason() {
    assert!(has_marker(
        "x(); // lwy:fail-open a hint only",
        "lwy:fail-open"
    ));
    assert!(has_marker("// lwy:fail-open a hint only", "lwy:fail-open"));
    assert!(!has_marker("x(); // lwy:fail-open", "lwy:fail-open"));
    assert!(!has_marker(
        "let s = \"lwy:fail-open why\";",
        "lwy:fail-open"
    ));
}
