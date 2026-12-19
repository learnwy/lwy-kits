//! The walker: every maintained Rust file under a repository's trees.

use std::path::{Path, PathBuf};

/// One scanned file: its `/`-separated path from the repository root and its text.
pub struct SourceFile {
    /// The path from the repository root, `/`-separated.
    pub rel: String,
    /// The file's text.
    pub text: String,
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("read directory entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "target" && name != "node_modules" && !name.starts_with('.') {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Every Rust file under each of `trees` (directories relative to `root`), sorted by path;
/// `target/`, `node_modules/`, and dot directories are skipped.
///
/// # Panics
///
/// When a tree cannot be read or holds no Rust file: a gate that examined nothing would pass
/// for the wrong reason (a moved tree, a misspelt name), so the walker refuses instead.
pub fn source_files(root: &Path, trees: &[&str]) -> Vec<SourceFile> {
    assert!(!trees.is_empty(), "source_files: name at least one tree");
    let mut paths = Vec::new();
    for tree in trees {
        let before = paths.len();
        rust_files(&root.join(tree), &mut paths);
        assert!(
            paths.len() > before,
            "source_files: scanned zero Rust files under {}; the gate would pass on nothing",
            root.join(tree).display()
        );
    }
    paths.sort();
    paths
        .into_iter()
        .map(|path| SourceFile {
            rel: path
                .strip_prefix(root)
                .expect("walked under the root")
                .to_string_lossy()
                .replace('\\', "/"),
            text: std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display())),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_rust_files_and_skips_build_output() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src/target")).unwrap();
        std::fs::write(dir.path().join("src/a.rs"), "fn a() {}").unwrap();
        std::fs::write(dir.path().join("src/target/b.rs"), "fn b() {}").unwrap();
        std::fs::write(dir.path().join("src/notes.md"), "x").unwrap();
        let files = source_files(dir.path(), &["src"]);
        let rels: Vec<&str> = files.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(rels, ["src/a.rs"]);
    }

    #[test]
    #[should_panic(expected = "scanned zero Rust files")]
    fn a_tree_without_rust_files_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/readme.md"), "x").unwrap();
        source_files(dir.path(), &["src"]);
    }
}
