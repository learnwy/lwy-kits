//! The repository's files and writing the generated ones.

use crate::project::{Output, Project};
use std::path::Path;
use std::process::Command;

/// The files under `root` as Git sees them: tracked plus untracked, minus ignored, relative to
/// `root`, `/`-separated. A tracked path deleted in the working tree is left out: the index still
/// lists it until the deletion is committed, and a file that no longer exists has nothing to audit.
pub fn git_files(root: &Path) -> Result<Vec<String>, String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(root).args([
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ]);
    #[expect(
        clippy::disallowed_methods,
        reason = "lwy-design never imports a kit (arch/19), so lwy-proc is out of reach; this is \
                  one local, read-only `git ls-files` in a developer-run generator"
    )]
    let listed = git.output();
    let out = listed.map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files in {}: {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut files: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|p| !p.is_empty())
        .filter(|p| root.join(p).symlink_metadata().is_ok())
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// What writing one output did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// The file already had these bytes.
    UpToDate,
    /// The file was created or replaced.
    Wrote,
}

/// Write `output` under the project root when its bytes differ (parents are created).
pub fn write_output(project: &Project, output: &Output) -> Result<Written, String> {
    if project.read(&output.path).ok().as_deref() == Some(output.text.as_str()) {
        return Ok(Written::UpToDate);
    }
    let path = project.root.join(&output.path);
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, &output.text))
        .map(|()| Written::Wrote)
        .map_err(|e| format!("{}: {e}", output.path))
}
