//! Repository gates for lwy-design: the source scans every lwy repository runs, over every crate
//! in this workspace, with the shapes from `lwy-source-scan` (lwy-rust):
//!
//! - a test pinning a collection's size to a literal of 10 or more (a count of the embedded
//!   icons, tokens, or countries breaks on every addition and passes a wrong entry with the
//!   same count; `// lwy:count-is-behavior <reason>` marks a count that is the behavior);
//! - a request or response error stringified into a message (its text names the URL);
//! - a config or state parse whose error becomes an empty value (`// lwy:fail-open <reason>`
//!   marks a documented one).
//!
//! The walker refuses a tree with no Rust file, so these cannot pass by scanning nothing.

use std::path::{Path, PathBuf};

use lwy_source_scan::{
    SourceFile, fail_open_parse, is_test_path, lines_where, lines_where_from,
    pinned_collection_size, production_text, source_files, stringified_url_error, test_start,
    uses_outbound_client,
};

/// The lwy-design repository root (this crate lives at `crates/lwy-design-tokens`).
fn files() -> Vec<SourceFile> {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    source_files(&root, &["crates"])
}

fn assert_clean(found: Vec<String>, what: &str) {
    assert!(found.is_empty(), "{what}:\n{}", found.join("\n"));
}

#[test]
fn the_scan_sees_every_crate() {
    let files = files();
    for expected in [
        "crates/lwy-design-tokens/src/lib.rs",
        "crates/lwy-i18n/src/lib.rs",
        "crates/lwy-codegen/src/lib.rs",
        "crates/lwy-wire/src/lib.rs",
    ] {
        assert!(
            files.iter().any(|file| file.rel == expected),
            "the walker missed {expected}"
        );
    }
}

#[test]
fn tests_do_not_pin_collection_sizes() {
    let found = files()
        .iter()
        .flat_map(|file| {
            test_start(file).map_or_else(Vec::new, |first| {
                lines_where_from(&file.text, &file.rel, first, pinned_collection_size)
            })
        })
        .collect();
    assert_clean(
        found,
        "pinned collection size (assert each entry's property and name the entries callers \
         depend on; mark a count that is the behavior `// lwy:count-is-behavior <reason>`)",
    );
}

#[test]
fn request_failures_do_not_carry_their_url() {
    let found = files()
        .iter()
        .filter(|file| uses_outbound_client(&file.text))
        .flat_map(|file| lines_where(&file.text, &file.rel, stringified_url_error))
        .collect();
    assert_clean(
        found,
        "a reqwest error's text names its URL (report `lwy_http::describe_error(&e)`)",
    );
}

#[test]
fn parse_errors_are_not_turned_into_empty_values() {
    let found = files()
        .iter()
        .filter(|file| !is_test_path(&file.rel))
        .flat_map(|file| lines_where(&production_text(&file.text), &file.rel, fail_open_parse))
        .collect();
    assert_clean(
        found,
        "a parse error becomes an empty value (propagate it; mark a documented fallback \
         `// lwy:fail-open <reason>`)",
    );
}
