//! Identifier spelling for the target languages.

/// `store.changed`, `bad_request`, `can-control` → `storeChanged`, `badRequest`, `canControl`.
pub fn camel(wire: &str) -> String {
    let mut out = String::with_capacity(wire.len());
    let mut upper = false;
    for c in wire.chars() {
        if c.is_ascii_alphanumeric() {
            if upper && !out.is_empty() {
                out.push(c.to_ascii_uppercase());
            } else if out.is_empty() {
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c);
            }
            upper = false;
        } else {
            upper = true;
        }
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// The type name of one union alternative: the union's name, then the tag in PascalCase
/// (`Schedule` + `daily` → `ScheduleDaily`, `Findings` + `not-read` → `FindingsNotRead`).
pub fn case_type(union: &str, tag: &str) -> String {
    let tail = camel(tag);
    let mut chars = tail.trim_start_matches('_').chars();
    let tail = chars.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + chars.as_str()
    });
    format!("{union}{tail}")
}

/// `ErrorCode` → `errorCode`.
pub fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_lowercase().to_string() + chars.as_str()
    })
}

const SWIFT_KEYWORDS: &[&str] = &[
    "associatedtype",
    "class",
    "deinit",
    "enum",
    "extension",
    "fileprivate",
    "func",
    "import",
    "init",
    "inout",
    "internal",
    "let",
    "open",
    "operator",
    "private",
    "protocol",
    "public",
    "rethrows",
    "static",
    "struct",
    "subscript",
    "typealias",
    "var",
    "break",
    "case",
    "continue",
    "default",
    "defer",
    "do",
    "else",
    "fallthrough",
    "for",
    "guard",
    "if",
    "in",
    "repeat",
    "return",
    "switch",
    "where",
    "while",
    "as",
    "catch",
    "false",
    "is",
    "nil",
    "self",
    "Self",
    "super",
    "throw",
    "throws",
    "true",
    "try",
    "Type",
    "Protocol",
];

/// A Swift identifier, back-quoted when it is a keyword.
pub fn swift_ident(name: &str) -> String {
    if SWIFT_KEYWORDS.contains(&name) {
        format!("`{name}`")
    } else {
        name.to_owned()
    }
}

/// A string literal both TypeScript (single quotes) and the wire agree on.
pub fn ts_string(value: &str) -> String {
    let mut out = String::from("'");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// A Swift string literal.
pub fn swift_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Doc comment lines with `prefix` (`/// `, ` * `), one per source line.
pub fn doc_lines(doc: &str, indent: &str, prefix: &str) -> String {
    doc.lines()
        .map(|line| {
            if line.trim().is_empty() {
                format!("{indent}{}\n", prefix.trim_end())
            } else {
                format!("{indent}{prefix}{line}\n")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camel_case_from_every_wire_spelling() {
        assert_eq!(camel("store.changed"), "storeChanged");
        assert_eq!(camel("bad_request"), "badRequest");
        assert_eq!(camel("can_control"), "canControl");
        assert_eq!(camel("menu-bar"), "menuBar");
        assert_eq!(camel("expiresIn"), "expiresIn");
        assert_eq!(camel("Manage"), "manage");
        assert_eq!(swift_ident("default"), "`default`");
        assert_eq!(swift_ident("code"), "code");
        assert_eq!(lower_first("ErrorCode"), "errorCode");
        assert_eq!(case_type("Schedule", "daily"), "ScheduleDaily");
        assert_eq!(case_type("Findings", "not-read"), "FindingsNotRead");
        assert_eq!(ts_string("it's"), "'it\\'s'");
        assert_eq!(swift_string("a\"b"), "\"a\\\"b\"");
    }
}
