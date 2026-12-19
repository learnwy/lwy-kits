//! A table as a fully generated Apple string catalog (`Localizable.xcstrings`,
//! `InfoPlist.xcstrings`) in Xcode's own formatting, ported from lwy's `shell_strings/xcstrings.rs`:
//! two-space indentation, `" : "` between a member name and its value, members sorted the way
//! Xcode sorts them, `/` and non-ASCII unescaped, and a final newline. Entries are
//! `extractionState: manual` (products set `SWIFT_EMIT_LOC_STRINGS: NO`), and a note becomes the
//! entry's `comment`.
//!
//! Placeholders become positional format specifiers: `{name}` is `%N$@` (text and numbers, which
//! the accessor formats for the locale) or `%N$lld` (`int`), numbered by first appearance in the
//! source text; `{{`/`}}` become single braces, and in a text with placeholders `%` is `%%`.
//! A plural block becomes a `substitutions` plural variation (see [`substitutions`]).

mod substitutions;

use crate::core::catalog::ParamKind;
use crate::core::table::{Row, Table};
use crate::core::text::{Segment, json_string, segments};
use std::cmp::Ordering;

/// Xcode's member order: case-insensitive, digit runs compared by value, then by bytes so the
/// order is total.
pub fn xcode_order(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut run = String::new();
                    while let Some(c) = it.next_if(char::is_ascii_digit) {
                        run.push(c);
                    }
                    run
                };
                let (m, n) = (take(&mut x), take(&mut y));
                let (m, n) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
                let by_value = m.len().cmp(&n.len()).then_with(|| m.cmp(n));
                if by_value != Ordering::Equal {
                    return by_value;
                }
            }
            (Some(c), Some(d)) => {
                let by_char = c.to_lowercase().cmp(d.to_lowercase());
                if by_char != Ordering::Equal {
                    return by_char;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// A parameter's 1-based argument number and format specifier.
fn argument(name: &str, params: &[(String, ParamKind)]) -> (usize, &'static str) {
    let (n, kind) = params
        .iter()
        .enumerate()
        .find(|(_, (p, _))| p == name)
        .map_or((0, ParamKind::String), |(i, (_, k))| (i + 1, *k));
    (n, if kind == ParamKind::Int { "lld" } else { "@" })
}

/// Segments as an Apple format string. Within a plural branch `selector` is `%arg`; a plural
/// block is its substitution, `%#@<name>@` (named by [`substitutions::names`]).
fn format_parts(
    parts: &[Segment<'_>],
    params: &[(String, ParamKind)],
    selector: Option<&str>,
    names: &mut substitutions::Names,
) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            Segment::Literal(s) if params.is_empty() => out.push_str(s),
            Segment::Literal(s) => out.push_str(&s.replace('%', "%%")),
            Segment::Placeholder(name) if Some(*name) == selector => out.push_str("%arg"),
            Segment::Placeholder(name) => {
                let (n, spec) = argument(name, params);
                out.push_str(&format!("%{n}${spec}"));
            }
            Segment::Plural(block) => out.push_str(&format!("%#@{}@", names.next(block.name))),
        }
    }
    out
}

/// A catalog text as an Apple format string; a plural block becomes `%#@<name>@`, whose forms
/// [`substitutions::render`] writes.
pub fn apple_format(text: &str, params: &[(String, ParamKind)]) -> String {
    let Ok(parts) = segments(text) else {
        return text.to_owned();
    };
    format_parts(&parts, params, None, &mut substitutions::Names::default())
}

fn render_row(row: &Row, languages: &[String]) -> String {
    let mut langs: Vec<&String> = languages.iter().collect();
    langs.sort_by(|a, b| xcode_order(a, b));
    let localizations: Vec<String> = langs
        .iter()
        .map(|lang| {
            let text = row.text(lang);
            format!(
                "        {} : {{\n          \"stringUnit\" : {{\n            \"state\" : \"translated\",\n            \"value\" : {}\n          }}{}\n        }}",
                json_string(lang),
                json_string(&apple_format(text, &row.params)),
                substitutions::render(text, &row.params)
            )
        })
        .collect();
    let comment = row
        .note
        .as_ref()
        .map(|n| format!("      \"comment\" : {},\n", json_string(n)))
        .unwrap_or_default();
    format!(
        "    {} : {{\n{comment}      \"extractionState\" : \"manual\",\n      \"localizations\" : {{\n{}\n      }}\n    }}",
        json_string(&row.key),
        localizations.join(",\n")
    )
}

/// Render the whole string catalog.
pub fn render_xcstrings(table: &Table) -> String {
    let mut rows: Vec<&Row> = table.rows.iter().collect();
    rows.sort_by(|a, b| xcode_order(&a.key, &b.key));
    let entries: Vec<String> = rows
        .iter()
        .map(|r| render_row(r, &table.languages))
        .collect();
    let body = if entries.is_empty() {
        "\n".to_owned()
    } else {
        format!("{}\n", entries.join(",\n"))
    };
    format!(
        "{{\n  \"sourceLanguage\" : {},\n  \"strings\" : {{\n{body}  }},\n  \"version\" : \"1.0\"\n}}\n",
        json_string(&table.source)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, en: &str, zh: &str, params: &[(&str, ParamKind)]) -> Row {
        Row {
            key: key.into(),
            texts: vec![("en".into(), en.into()), ("zh-Hans".into(), zh.into())],
            params: params.iter().map(|(n, k)| ((*n).to_owned(), *k)).collect(),
            note: None,
            keep: false,
            origin: "t".into(),
        }
    }

    #[test]
    fn xcode_order_is_case_insensitive_and_numeric() {
        let mut keys = vec!["b", "B2", "a10", "a9", "A1", "a.b", "aB"];
        keys.sort_by(|a, b| xcode_order(a, b));
        assert_eq!(keys, ["a.b", "A1", "a9", "a10", "aB", "b", "B2"]);
        assert_eq!(xcode_order("ab", "Ab"), "ab".cmp("Ab"));
        assert_eq!(xcode_order("bfsVisited", "bfsVisitedCount"), Ordering::Less);
    }

    #[test]
    fn placeholders_become_positional_specifiers() {
        let p = [
            ("who".to_owned(), ParamKind::String),
            ("n".to_owned(), ParamKind::Int),
        ];
        assert_eq!(
            apple_format("{who} has {n} (100%)", &p),
            "%1$@ has %2$lld (100%%)"
        );
        assert_eq!(apple_format("{n} 个，{who}", &p), "%2$lld 个，%1$@");
        assert_eq!(apple_format("100% {{x}}", &[]), "100% {x}");
        let num = [("v".to_owned(), ParamKind::Number)];
        assert_eq!(apple_format("~{v}", &num), "~%1$@");
    }

    #[test]
    fn renders_xcode_formatting() {
        let mut t = Table::new("en", &["zh-Hans".to_owned(), "en".to_owned()]);
        let mut first = row("menu.quit", "Quit", "退出", &[]);
        first.note = Some("Menu bar / item".into());
        t.rows.push(row(
            "conn.count",
            "{n} open",
            "{n} 个",
            &[("n", ParamKind::Int)],
        ));
        t.rows.push(first);
        let expected = r#"{
  "sourceLanguage" : "en",
  "strings" : {
    "conn.count" : {
      "extractionState" : "manual",
      "localizations" : {
        "en" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "%1$lld open"
          }
        },
        "zh-Hans" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "%1$lld 个"
          }
        }
      }
    },
    "menu.quit" : {
      "comment" : "Menu bar / item",
      "extractionState" : "manual",
      "localizations" : {
        "en" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "Quit"
          }
        },
        "zh-Hans" : {
          "stringUnit" : {
            "state" : "translated",
            "value" : "退出"
          }
        }
      }
    }
  },
  "version" : "1.0"
}
"#;
        assert_eq!(render_xcstrings(&t), expected);
        let parsed: serde_json::Value = serde_json::from_str(expected).unwrap();
        assert_eq!(parsed["strings"]["menu.quit"]["comment"], "Menu bar / item");
    }

    #[test]
    fn empty_catalog_is_valid_json() {
        let text = render_xcstrings(&Table::new("en", &["en".to_owned()]));
        assert!(
            serde_json::from_str::<serde_json::Value>(&text).is_ok(),
            "{text}"
        );
    }
}
