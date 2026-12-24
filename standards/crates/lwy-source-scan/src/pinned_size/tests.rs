use super::*;
use crate::lines_where;

fn hits(sample: &str) -> Vec<String> {
    lines_where(sample, "x.rs", pinned_collection_size)
}

#[test]
fn fires_on_a_pinned_catalog_size_in_every_spelling() {
    for line in [
        "assert_eq!(icons.sf_symbols().count(), 55);",
        "assert_eq!(all.countries.len(), 249, \"iso\");",
        "assert_eq!(1_000usize, rows.iter().count());",
        "assert!(routes.len() == 31);",
        "assert!(ok && catalog.keys().count() == 12, \"{x}\");",
    ] {
        assert!(pinned_collection_size(line, ""), "{line}");
    }
    let multi = "assert_eq!(\n    swift.matches(\"Country(\").count(),\n    249\n);\n\
                     assert_eq!(\n    249,\n    swift.lines().count(),\n);\n\
                     assert!(\n    tools.len() == 40,\n    \"msg\"\n);\n";
    let lines: Vec<String> = hits(multi)
        .iter()
        .map(|h| h[..h.find(": ").unwrap()].to_owned())
        .collect();
    assert_eq!(lines, ["x.rs:3", "x.rs:7", "x.rs:10"]);
}

#[test]
fn passes_fixture_counts_relations_and_bounds() {
    for line in [
        "assert_eq!(found.len(), 2, \"{found:?}\");",
        "assert_eq!(slices.len(), 8);",
        "assert_eq!(rendered.len(), all.countries.len());",
        "assert_eq!(output.stdout.len(), 1024 * 1024);",
        "assert_eq!(board.entries.len(), MAX_ENTRIES);",
        "assert!(catalog.entries.len() > 100);",
        "assert_eq!(names[12], \"x\");",
        "let n = s.matches(\"a, 99)\").count();",
    ] {
        assert!(!pinned_collection_size(line, ""), "{line}");
    }
}

#[test]
fn honours_the_marker_with_a_reason_only() {
    let reasoned = "// lwy:count-is-behavior a SHA-256 hex digest has 64 digits";
    assert!(!pinned_collection_size(
        "assert_eq!(hash.len(), 64);",
        reasoned
    ));
    assert!(!pinned_collection_size(
        "assert_eq!(hash.len(), 64); // lwy:count-is-behavior hex digest",
        ""
    ));
    assert!(pinned_collection_size(
        "assert_eq!(hash.len(), 64); // lwy:count-is-behavior",
        ""
    ));
    assert!(pinned_collection_size(
        "assert_eq!(hash.len(), 64);",
        "let x = 1;"
    ));
    assert_eq!(
        hits("// assert_eq!(icons.len(), 55);\n"),
        Vec::<String>::new()
    );
}
