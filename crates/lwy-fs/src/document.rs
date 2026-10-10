//! Document splitting: `---\n<frontmatter>\n---\n<body>` -> `(frontmatter_yaml, body)`.
//!
//! **The body is preserved byte for byte.** Splitting neither parses nor normalizes the body. On
//! reassembly the body is re-appended as is; only the frontmatter region is re-emitted.

/// Split error.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SplitError {
    /// The document does not start with a `---` line.
    #[error("missing opening `---` frontmatter fence")]
    NoOpen,
    /// No closing `---` line follows the opening fence.
    #[error("missing closing `---` frontmatter fence")]
    NoClose,
}

/// A split document: frontmatter yaml (without fences) + body (the original text after the
/// fence, preserved byte for byte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDoc {
    /// The yaml text between the two `---` fences (excluding the fence lines themselves).
    pub frontmatter: String,
    /// All original text after the closing `---` (including the following newline and blank
    /// lines, preserved byte for byte).
    pub body: String,
}

/// Split a document into frontmatter + body. It must start with `---\n` and have a closing
/// `---` at the start of a line.
pub fn split_document(content: &str) -> Result<SplitDoc, SplitError> {
    let rest = content.strip_prefix("---\n").ok_or(SplitError::NoOpen)?;
    // Closing fence: the first line that starts with `---`; returns its line start offset.
    let close = find_close_fence(rest).ok_or(SplitError::NoClose)?;
    let frontmatter = rest[..close].to_string(); // includes the newline before `---`
    let after = &rest[close..]; // starts at `---`
    let after = after.strip_prefix("---").unwrap_or(after);
    // The body keeps all original text after the fence line (including the newline that
    // immediately follows), byte for byte.
    let body = after.strip_prefix('\n').unwrap_or(after).to_string();
    Ok(SplitDoc { frontmatter, body })
}

/// Reassemble: `---\n{frontmatter}---\n{body}`. The frontmatter comes from typed emit (which
/// carries its own trailing newline). The body is re-attached as is.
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

/// Find the line start offset in `rest` of the closing `---` fence at the start of a line.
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
        // Reassemble with the same frontmatter -> original bytes.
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
        // A `---` rule inside the body must not be taken as a fence (the closing fence is the
        // first one).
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
