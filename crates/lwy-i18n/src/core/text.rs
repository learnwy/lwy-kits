//! Text-level rules shared by every catalog check and renderer: the `{name}` placeholder grammar
//! (with `{{` and `}}` as literal braces), the key format, the CJK ranges the audit looks for, and
//! identifier casing for generated code. A `{name, plural, ...}` block is parsed by
//! [`crate::core::plural`].

use crate::core::plural::{self, Plural};
use thiserror::Error;

/// One piece of a catalog text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment<'a> {
    /// Literal text, with `{{`/`}}` already reduced to one brace each.
    Literal(String),
    /// A `{name}` placeholder.
    Placeholder(&'a str),
    /// A `{name, plural, ...}` block.
    Plural(Plural<'a>),
}

/// Why a text does not follow the placeholder grammar.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PlaceholderError {
    /// A `{` that neither opens a placeholder nor is doubled.
    #[error("unmatched `{{` at byte {0}; write `{{{{` for a literal brace")]
    UnmatchedOpen(usize),
    /// A `}` that neither closes a placeholder nor is doubled.
    #[error("unmatched `}}` at byte {0}; write `}}}}` for a literal brace")]
    UnmatchedClose(usize),
    /// `{...}` whose name is not an identifier.
    #[error("`{{{0}}}` is not a placeholder: a name is a letter or `_` then letters, digits, `_`")]
    BadName(String),
    /// A `{name, plural, ...}` block that does not follow the plural grammar.
    #[error("{0}")]
    Plural(String),
}

/// Whether `name` is a placeholder name: `[A-Za-z_][A-Za-z0-9_]*`.
pub fn is_param_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Split `text` into literal and placeholder segments.
pub fn segments(text: &str) -> Result<Vec<Segment<'_>>, PlaceholderError> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut literal = String::new();
    let mut i = 0;
    let mut run = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' if bytes.get(i + 1) == Some(&b'{') => {
                literal.push_str(&text[run..i]);
                literal.push('{');
                i += 2;
                run = i;
            }
            b'}' if bytes.get(i + 1) == Some(&b'}') => {
                literal.push_str(&text[run..i]);
                literal.push('}');
                i += 2;
                run = i;
            }
            b'{' if plural::header(text, i).is_some() => {
                let (name, rest) = plural::header(text, i).unwrap_or_default();
                let (block, end) = plural::parse(text, name, rest)?;
                literal.push_str(&text[run..i]);
                if !literal.is_empty() {
                    out.push(Segment::Literal(std::mem::take(&mut literal)));
                }
                out.push(Segment::Plural(block));
                i = end;
                run = i;
            }
            b'{' => {
                let close = text[i + 1..]
                    .find(['{', '}'])
                    .map(|n| i + 1 + n)
                    .filter(|&n| bytes[n] == b'}')
                    .ok_or(PlaceholderError::UnmatchedOpen(i))?;
                let name = &text[i + 1..close];
                if !is_param_name(name) {
                    return Err(PlaceholderError::BadName(name.to_owned()));
                }
                literal.push_str(&text[run..i]);
                if !literal.is_empty() {
                    out.push(Segment::Literal(std::mem::take(&mut literal)));
                }
                out.push(Segment::Placeholder(name));
                i = close + 1;
                run = i;
            }
            b'}' => return Err(PlaceholderError::UnmatchedClose(i)),
            _ => i += 1,
        }
    }
    literal.push_str(&text[run..]);
    if !literal.is_empty() {
        out.push(Segment::Literal(literal));
    }
    Ok(out)
}

/// The placeholder names of `text` in order of first appearance; a plural block's selector comes
/// before the placeholders of its branches.
pub fn placeholders(text: &str) -> Result<Vec<&str>, PlaceholderError> {
    fn collect<'a>(parts: &[Segment<'a>], names: &mut Vec<&'a str>) {
        for segment in parts {
            match segment {
                Segment::Placeholder(name) if !names.contains(name) => names.push(name),
                Segment::Plural(block) => {
                    if !names.contains(&block.name) {
                        names.push(block.name);
                    }
                    for (_, form) in &block.forms {
                        collect(form, names);
                    }
                }
                _ => {}
            }
        }
    }
    let mut names = Vec::new();
    collect(&segments(text)?, &mut names);
    Ok(names)
}

/// The selectors of `text`'s plural blocks, in order of first appearance.
pub fn plural_names(text: &str) -> Result<Vec<&str>, PlaceholderError> {
    let mut names: Vec<&str> = Vec::new();
    for segment in segments(text)? {
        match segment {
            Segment::Plural(block) if !names.contains(&block.name) => names.push(block.name),
            _ => {}
        }
    }
    Ok(names)
}

/// Whether `text` contains a brace, which plain-text sources (titles) do not allow.
pub fn has_placeholder_syntax(text: &str) -> bool {
    text.contains(['{', '}'])
}

/// Whether `key` is a catalog key: `^[a-z][A-Za-z0-9]*([./-][A-Za-z0-9]+)*$`. `/` is accepted
/// beside `.` and `-` because feature ids contain it (`feature.entities/skill`).
pub fn is_key(key: &str) -> bool {
    let mut parts = key.split(['.', '/', '-']);
    let first = parts.next().unwrap_or_default();
    first.starts_with(|c: char| c.is_ascii_lowercase())
        && first.chars().all(|c| c.is_ascii_alphanumeric())
        && parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// The code-point ranges the audit and the lint rules treat as CJK: unified ideographs and
/// extension A, compatibility ideographs, extensions B and later, CJK symbols and punctuation,
/// and the fullwidth forms. Written out, never `\p{Han}`, so every tool agrees on the set.
pub const CJK_RANGES: &[(char, char)] = &[
    ('\u{3400}', '\u{4DBF}'),
    ('\u{4E00}', '\u{9FFF}'),
    ('\u{F900}', '\u{FAFF}'),
    ('\u{20000}', '\u{2FA1F}'),
    ('\u{3000}', '\u{303F}'),
    ('\u{FF00}', '\u{FFEF}'),
];

/// Whether `c` falls in [`CJK_RANGES`].
pub fn is_cjk(c: char) -> bool {
    CJK_RANGES.iter().any(|&(lo, hi)| (lo..=hi).contains(&c))
}

/// Whether `text` contains a [`CJK_RANGES`] character.
pub fn has_cjk(text: &str) -> bool {
    text.chars().any(is_cjk)
}

/// `lowerCamelCase` of the alphanumeric words of `text` (`shell.layout-hint` → `shellLayoutHint`).
pub fn lower_camel(text: &str) -> String {
    let mut out = String::new();
    for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else { continue };
        if out.is_empty() {
            out.push(first.to_ascii_lowercase());
        } else {
            out.push(first.to_ascii_uppercase());
        }
        out.extend(chars);
    }
    out
}

/// `UpperCamelCase` of the alphanumeric words of `text`.
pub fn upper_camel(text: &str) -> String {
    let lower = lower_camel(text);
    let mut chars = lower.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + chars.as_str()
    })
}

/// A JSON (and TypeScript) string literal; serde_json leaves `/` and non-ASCII unescaped, as Xcode
/// does.
pub fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| unreachable!("a string always serializes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_split_placeholders_and_reduce_doubled_braces() {
        assert_eq!(
            segments("{count} of {{all}} {n_2}").unwrap(),
            vec![
                Segment::Placeholder("count"),
                Segment::Literal(" of {all} ".into()),
                Segment::Placeholder("n_2"),
            ]
        );
        assert_eq!(
            segments("plain").unwrap(),
            vec![Segment::Literal("plain".into())]
        );
        assert_eq!(segments("").unwrap(), vec![]);
    }

    #[test]
    fn segments_reject_stray_braces_and_bad_names() {
        assert_eq!(segments("a { b"), Err(PlaceholderError::UnmatchedOpen(2)));
        assert_eq!(
            segments("a {b {c}"),
            Err(PlaceholderError::UnmatchedOpen(2))
        );
        assert_eq!(segments("a } b"), Err(PlaceholderError::UnmatchedClose(2)));
        assert_eq!(
            segments("{1x}"),
            Err(PlaceholderError::BadName("1x".into()))
        );
        assert_eq!(
            segments("{}"),
            Err(PlaceholderError::BadName(String::new()))
        );
        assert_eq!(
            segments("{a b}"),
            Err(PlaceholderError::BadName("a b".into()))
        );
    }

    #[test]
    fn placeholders_are_unique_in_first_appearance_order() {
        assert_eq!(placeholders("{b} {a} {b}").unwrap(), vec!["b", "a"]);
    }

    #[test]
    fn key_format() {
        for ok in [
            "a",
            "group.manage",
            "shell.conn.fingerprint-mismatch",
            "feature.entities/skill",
        ] {
            assert!(is_key(ok), "{ok}");
        }
        for bad in ["", "A.b", "1a", "a..b", "a.", "a_b", "a.b c", ".a", "a-"] {
            assert!(!is_key(bad), "{bad}");
        }
    }

    #[test]
    fn cjk_ranges_cover_han_punctuation_and_fullwidth_but_not_kana_or_latin() {
        for c in ['中', '㐀', '豈', '\u{20000}', '\u{2FA1F}', '。', '（', '，'] {
            assert!(is_cjk(c), "{c:?}");
        }
        for c in ['a', 'é', 'あ', 'ア', '한', '—', '…'] {
            assert!(!is_cjk(c), "{c:?}");
        }
        assert!(has_cjk("lwy 管理"));
        assert!(!has_cjk("lwy Manager"));
    }

    #[test]
    fn identifier_casing() {
        assert_eq!(lower_camel("shell.layout-hint"), "shellLayoutHint");
        assert_eq!(
            lower_camel("feature.entities/skill"),
            "featureEntitiesSkill"
        );
        assert_eq!(lower_camel("Workspace.Manage"), "workspaceManage");
        assert_eq!(upper_camel("shell"), "Shell");
        assert_eq!(upper_camel("group"), "Group");
        assert_eq!(upper_camel(""), "");
    }
}
