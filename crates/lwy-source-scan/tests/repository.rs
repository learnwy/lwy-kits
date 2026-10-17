//! Repository gates for lwy-rust: the source scans the products run over their own trees, here
//! over every crate in this workspace, with the shapes from `lwy-source-scan` itself.
//!
//! - a test pinning a collection's size to a literal of 10 or more;
//! - a request or response error stringified into a message (its text names the URL);
//! - a config or state parse whose error becomes an empty value (`// lwy:fail-open <reason>`
//!   marks a documented one);
//! - a hand-rolled temp-then-rename or civil-date math outside the crate that owns it.
//!
//! The walker refuses a tree with no Rust file, so these cannot pass by scanning nothing.

use std::path::{Path, PathBuf};

use lwy_source_scan::{
    SourceFile, covered, fail_open_parse, hand_rolled_date, is_test_path, lines_where,
    lines_where_from, pinned_collection_size, production_text, renames_a_temp, source_files,
    stringified_url_error, test_start, uses_outbound_client,
};

/// The lwy-rust repository root (this crate lives at `crates/lwy-source-scan`).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// This crate spells every shape it rejects in its definitions and unit tests.
const SHAPE_OWNER: &str = "crates/lwy-source-scan/src/";

fn files() -> Vec<SourceFile> {
    source_files(&repo_root(), &["crates"])
        .into_iter()
        .filter(|file| !covered(SHAPE_OWNER, &file.rel))
        .collect()
}

fn production_hits(
    files: &[SourceFile],
    owners: &[&str],
    shape: impl Fn(&str, &str) -> bool + Copy,
) -> Vec<String> {
    files
        .iter()
        .filter(|file| !is_test_path(&file.rel))
        .filter(|file| !owners.iter().any(|owner| covered(owner, &file.rel)))
        .flat_map(|file| lines_where(&production_text(&file.text), &file.rel, shape))
        .collect()
}

fn assert_clean(found: Vec<String>, what: &str) {
    assert!(found.is_empty(), "{what}:\n{}", found.join("\n"));
}

#[test]
fn the_scan_sees_every_crate() {
    let files = files();
    for expected in [
        "crates/lwy-fs/src/lib.rs",
        "crates/lwy-http/src/lib.rs",
        "crates/lwy-time/src/lib.rs",
        "crates/lwy-source-scan/tests/repository.rs",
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
fn request_failures_go_through_describe_error() {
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
    assert_clean(
        production_hits(&files(), &[], fail_open_parse),
        "a parse error becomes an empty value (propagate it; mark a documented fallback \
         `// lwy:fail-open <reason>`)",
    );
}

#[test]
fn temp_renames_and_date_math_stay_in_their_owners() {
    assert_clean(
        production_hits(&files(), &["crates/lwy-fs/src/"], |code, _| {
            renames_a_temp(code)
        }),
        "hand-rolled temp-then-rename (use `lwy_fs::atomic_write` or `atomic_write_with`)",
    );
    assert_clean(
        production_hits(&files(), &["crates/lwy-time/src/"], |code, _| {
            hand_rolled_date(code)
        }),
        "hand-rolled civil-date math or timestamp text (use lwy_time)",
    );
}
