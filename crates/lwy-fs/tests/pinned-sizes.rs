//! Repository gate: a test does not pin how many entries a collection holds. A count of a
//! growing table (routes, route classes, error kinds) breaks on every legitimate addition and
//! passes a wrong entry with the same count; assert each entry's property and name the entries
//! callers depend on instead. In test code (a `tests/` file, or a file's lines from its first
//! `#[cfg(test)]`) this fails on a `.len()`/`.count()` followed by `, N` or ` == N` with a
//! literal `N` of 10 or more (smaller counts are the fixtures a test built), on one line or
//! across an `assert_eq!`'s argument lines; `// lwy:count-is-behavior <reason>` on the line or
//! the line before exempts a count that is the behavior. The products run the fuller shape from
//! `lwy_test_support::source_scan::pinned_collection_size`; this copy (also in lwy-design)
//! stays this small. It lives in lwy-fs beside the other workspace-wide gate.

use std::path::{Path, PathBuf};

const MARKER: &str = "// lwy:count-is-behavior ";

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// A decimal literal of at least 10 that ends its argument.
fn large(rest: &str) -> bool {
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '_')
        .unwrap_or(rest.len());
    let tail = rest[end..].trim_start();
    rest[..end]
        .replace('_', "")
        .parse::<u64>()
        .is_ok_and(|n| n >= 10)
        && (tail.is_empty() || tail.starts_with([')', ',', ';', '&', '|']))
}

fn pinned(code: &str, previous: &str) -> bool {
    if code.contains(MARKER) || previous.contains(MARKER) {
        return false;
    }
    [".len()", ".count()"].iter().any(|call| {
        [", ", " == "]
            .iter()
            .any(|sep| code.split(&format!("{call}{sep}")).skip(1).any(large))
            || (previous.ends_with(&format!("{call},")) && large(code))
    })
}

/// 1-based numbers of the pinned-size lines in test code.
fn hits(text: &str, whole_file_is_test: bool) -> Vec<usize> {
    let mut in_test = whole_file_is_test;
    let mut previous = "";
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = line.trim();
        in_test |= code == "#[cfg(test)]";
        if in_test && !code.starts_with("//") && pinned(code, previous) {
            out.push(n + 1);
        }
        if !code.is_empty() {
            previous = code;
        }
    }
    out
}

#[test]
fn tests_do_not_pin_collection_sizes() {
    let own = Path::new(file!()).file_name().expect("this file's name");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    let found: Vec<String> = files
        .iter()
        .filter(|path| path.file_name() != Some(own))
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("read source");
            let is_test = path.components().any(|c| c.as_os_str() == "tests");
            hits(&text, is_test)
                .into_iter()
                .map(move |line| format!("{}:{line}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "pinned collection size (assert each entry's property and name the entries callers \
         depend on; mark a count that is the behavior `{MARKER}<reason>`):\n{}",
        found.join("\n")
    );
}

#[test]
fn scan_flags_large_counts_in_test_code_only() {
    let text = "assert_eq!(v.len(), 40);\n#[cfg(test)]\n\
                assert_eq!(routes.count(), 55);\n\
                assert_eq!(rows.len(), 3);\n\
                assert!(classes.len() == 28 && ok);\n\
                assert_eq!(out.len(), 1024 * 1024);\n\
                assert_eq!(\n    table.iter().count(),\n    249\n);\n\
                // lwy:count-is-behavior a SHA-256 hex digest\n\
                assert_eq!(digest.len(), 64);\n";
    assert_eq!(hits(text, false), [3, 5, 9]);
}
