//! `git_files` lists what exists: a tracked file deleted in the working tree (the index still
//! holds it until the deletion is committed) is not audited by name.

use lwy_i18n::files::git_files;
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args);
    #[expect(
        clippy::disallowed_methods,
        reason = "test fixture: a throwaway repository, one short local git command"
    )]
    let status = command.status().expect("git runs");
    assert!(status.success(), "git {args:?}");
}

#[test]
fn a_deleted_tracked_file_is_not_listed() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("git-files-deleted");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    std::fs::write(root.join("kept.ts"), "export {};\n").unwrap();
    std::fs::write(root.join("gone.messages.ts"), "export {};\n").unwrap();
    git(&root, &["add", "kept.ts", "gone.messages.ts"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    std::fs::remove_file(root.join("gone.messages.ts")).unwrap();
    std::fs::write(root.join("new.ts"), "export {};\n").unwrap();

    assert_eq!(git_files(&root).unwrap(), ["kept.ts", "new.ts"]);
}
