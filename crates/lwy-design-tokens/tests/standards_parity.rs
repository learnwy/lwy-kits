//! The Rust formatting and lint settings come from lwy-standards (`libs/standards`, mounted next
//! to this repository). rustfmt has no `extends`, so `rustfmt.toml` is a copy, and Cargo cannot
//! include a lint table from another file, so the workspace `Cargo.toml` carries the Clippy preset
//! verbatim. These tests fail when either copy drifts from the library.

use std::path::{Path, PathBuf};

fn workspace_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn standards_file(rel: &str) -> String {
    let path = workspace_dir().join("../standards").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}\nlwy-standards must be checked out next to lwy-design (libs/standards)",
            path.display()
        )
    })
}

fn workspace_file(rel: &str) -> String {
    let path = workspace_dir().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn rustfmt_config_equals_the_standard() {
    assert_eq!(
        workspace_file("rustfmt.toml"),
        standards_file("rust/rustfmt.toml"),
        "rustfmt.toml drifted from libs/standards/rust/rustfmt.toml; copy the library file"
    );
}

#[test]
fn clippy_config_equals_the_standard() {
    assert_eq!(
        workspace_file("clippy.toml"),
        standards_file("rust/clippy.toml"),
        "clippy.toml drifted from libs/standards/rust/clippy.toml; copy the library file"
    );
}

#[test]
fn editorconfig_equals_the_standard() {
    assert_eq!(
        workspace_file(".editorconfig"),
        standards_file("editorconfig/.editorconfig"),
        ".editorconfig drifted from libs/standards/editorconfig/.editorconfig; copy the library file"
    );
}

#[test]
fn workspace_lints_contain_the_standard_preset() {
    let preset = standards_file("rust/workspace-lints.toml");
    let start = preset
        .find("\n[workspace.lints")
        .expect("the preset declares a [workspace.lints.*] table");
    let tables = &preset[start + 1..];
    assert!(
        workspace_file("Cargo.toml").contains(tables),
        "Cargo.toml must contain the lwy-standards Clippy preset verbatim:\n{tables}"
    );
}
