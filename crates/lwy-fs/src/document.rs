//! 文档切分：`---\n<frontmatter>\n---\n<body>` → `(frontmatter_yaml, body)`。
//!
//! **body 逐字节保留**（never-touch，见 `docs/arch/10`）。切分不解析 body、不规范化。
//! 重组时 body 原样 re-append，只有 frontmatter 区经类型化 emit。

/// 切分错误。
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SplitError {
    #[error("missing opening `---` frontmatter fence")]
    NoOpen,
    #[error("missing closing `---` frontmatter fence")]
    NoClose,
}

/// 切分后的文档：frontmatter yaml（不含围栏）+ body（围栏后原文，逐字节保留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDoc {
    /// 两条 `---` 之间的 yaml 文本（不含首尾换行归属的围栏行）。
    pub frontmatter: String,
    /// 闭合 `---` 之后的全部原文（含其后的换行与空行，逐字节保留）。
    pub body: String,
}

/// 把文档切成 frontmatter + body。要求以 `---\n` 开头，且有闭合的行首 `---`。
pub fn split_document(content: &str) -> Result<SplitDoc, SplitError> {
    let rest = content.strip_prefix("---\n").ok_or(SplitError::NoOpen)?;
    // 闭合围栏：首个行首为 `---` 的行；返回其行起始偏移。
    let close = find_close_fence(rest).ok_or(SplitError::NoClose)?;
    let frontmatter = rest[..close].to_string(); // 含 `---` 前的换行
    let after = &rest[close..]; // 以 `---` 起
    let after = after.strip_prefix("---").unwrap_or(after);
    // body 保留围栏行之后的全部原文（含紧随的换行），逐字节。
    let body = after.strip_prefix('\n').unwrap_or(after).to_string();
    Ok(SplitDoc { frontmatter, body })
}

/// 重组：`---\n{frontmatter}---\n{body}`。frontmatter 由类型化 emit 提供（自带尾换行）。
/// body 原样接回。
pub fn join_document(frontmatter_yaml: &str, body: &str) -> String {
    let fm = if frontmatter_yaml.ends_with('\n') {
        frontmatter_yaml.to_string()
    } else {
        format!("{frontmatter_yaml}\n")
    };
    if body.is_empty() {
        format!("---\n{fm}---\n")
    } else {
        format!("---\n{fm}---\n{body}")
    }
}

/// 找行首 `---` 闭合围栏在 `rest` 中的行起始偏移。
fn find_close_fence(rest: &str) -> Option<usize> {
    let mut idx = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.strip_suffix('\n').unwrap_or(line);
        if trimmed == "---" {
            return Some(idx);
        }
        idx += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_rejoins_byte_stable() {
        let doc = "---\nid: x\nname: A\n---\n# A\n\n正文段落。\n";
        let s = split_document(doc).unwrap();
        assert_eq!(s.frontmatter, "id: x\nname: A\n");
        assert_eq!(s.body, "# A\n\n正文段落。\n");
        // 用同样的 frontmatter 重组 → 原字节。
        let rejoined = join_document(&s.frontmatter, &s.body);
        assert_eq!(rejoined, doc);
    }

    #[test]
    fn empty_body() {
        let doc = "---\nid: x\n---\n";
        let s = split_document(doc).unwrap();
        assert_eq!(s.frontmatter, "id: x\n");
        assert_eq!(s.body, "");
        assert_eq!(join_document(&s.frontmatter, &s.body), doc);
    }

    #[test]
    fn body_with_dashes_inside_preserved() {
        // body 里出现 `---` 分隔线不应被当成围栏（闭合围栏取第一处）。
        let doc = "---\nid: x\n---\nbody line\n\n---\n\nmore\n";
        let s = split_document(doc).unwrap();
        assert_eq!(s.frontmatter, "id: x\n");
        assert_eq!(s.body, "body line\n\n---\n\nmore\n");
        assert_eq!(join_document(&s.frontmatter, &s.body), doc);
    }

    #[test]
    fn missing_fences_error() {
        assert_eq!(split_document("no fence"), Err(SplitError::NoOpen));
        assert_eq!(
            split_document("---\nid: x\nno close"),
            Err(SplitError::NoClose)
        );
    }
}
