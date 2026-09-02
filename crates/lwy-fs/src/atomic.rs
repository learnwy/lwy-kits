//! 原子文件写入（infra）——收口全仓 8+ 份重复的 tmp→rename 实现。
//!
//! 统一约定（取各副本中最严格者）：
//! - 写临时文件 `<path>.lwytmp` → `sync_all()`（落盘）→ 可选 `chmod 0600`（在 rename 前设，避免窗口）→
//!   原子 `rename` 到目标。
//! - `mode: Some(0o600)` 用于 secret 文件（key/token）；`None` = 继承默认。
//!
//! 各调用方保留自己的 error 类型，用 `.map_err(...)` 包一层即可。纯 std，无新依赖。

use std::io::Write;
use std::path::Path;

/// 原子写字节。`mode` = Some(unix 权限位)（如 `0o600`）则在 rename 前设于临时文件。
///
/// 失败清理：任何步骤出错都尽力删除临时文件，不留半成品。
pub fn atomic_write(path: &Path, bytes: &[u8], mode: Option<u32>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // 临时文件与目标同目录（保证 rename 原子、跨盘不失败）。
    let tmp = tmp_sibling(path);
    let res = write_tmp_then_rename(&tmp, path, bytes, mode);
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// 原子写字符串（便捷包装）。
pub fn atomic_write_str(path: &Path, content: &str, mode: Option<u32>) -> std::io::Result<()> {
    atomic_write(path, content.as_bytes(), mode)
}

fn write_tmp_then_rename(
    tmp: &Path,
    path: &Path,
    bytes: &[u8],
    mode: Option<u32>,
) -> std::io::Result<()> {
    {
        let mut f = std::fs::File::create(tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    // 0600 等权限：在 rename 前设于临时文件——目标一出现即已受限，无“可读窗口”。
    #[cfg(unix)]
    if let Some(m) = mode {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(tmp, std::fs::Permissions::from_mode(m))?;
    }
    #[cfg(not(unix))]
    let _ = mode; // 非 unix 忽略权限位。
    std::fs::rename(tmp, path)
}

/// 同目录临时文件名 `<file>.lwytmp`（同目录保证 rename 原子）。
fn tmp_sibling(path: &Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    let mut tmp_name = name;
    tmp_name.push(".lwytmp");
    match path.parent() {
        Some(dir) => dir.join(tmp_name),
        None => std::path::PathBuf::from(tmp_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a/b/c.txt");
        atomic_write_str(&p, "hello", None).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "hello");
        // no tmp left behind.
        assert!(!dir.path().join("a/b/c.txt.lwytmp").exists());
    }

    #[test]
    fn overwrites_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f");
        atomic_write_str(&p, "one", None).unwrap();
        atomic_write_str(&p, "two", None).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "two");
    }

    #[test]
    #[cfg(unix)]
    fn mode_0600_is_applied() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("secret");
        atomic_write_str(&p, "sk-xxx", Some(0o600)).unwrap();
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn no_mode_leaves_default_readable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("public");
        atomic_write_str(&p, "x", None).unwrap();
        let mode = std::fs::metadata(&p).unwrap().permissions().mode();
        // default create is 0644-ish (umask-dependent); at least owner-readable, not forced 0600.
        assert!(mode & 0o400 != 0);
    }
}
