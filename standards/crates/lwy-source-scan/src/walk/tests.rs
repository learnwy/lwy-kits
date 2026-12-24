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
