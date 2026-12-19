//! Plural blocks in catalog texts, an ICU-like subset:
//!
//! ```text
//! {count} file(s)                                     ← rejected by the plural-suffix check
//! {count, plural, one {# file} other {# files}}      ← one block, `#` is the count
//! Pushed {count, plural, one {# branch} other {# branches}} to {remote}.
//! ```
//!
//! A block is `{<name>, plural, <category> {<text>} ...}`. The categories are the CLDR ones
//! (`zero`, `one`, `two`, `few`, `many`, `other`), each at most once, and `other` is required, so
//! every language can fall back to it (Chinese uses `other` alone). Inside a branch `#` is the
//! count formatted for the locale, `{name}` is another placeholder, and braces are structural:
//! `{{`/`}}` are not escapes there, and a branch holds no nested block. The selector is an `int`
//! parameter. Renderers: the web dictionaries keep the text as it is (the runtime selects the
//! branch with `Intl.PluralRules`); xcstrings renders a `substitutions` plural variation.

use crate::core::text::{PlaceholderError, Segment, is_param_name};

/// The CLDR plural categories a branch may name.
pub const CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// One plural block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plural<'a> {
    /// The selector placeholder (an `int` parameter).
    pub name: &'a str,
    /// Each branch's category and segments, in written order; `#` is a placeholder of `name`.
    pub forms: Vec<(&'a str, Vec<Segment<'a>>)>,
}

fn plural_error(message: impl Into<String>) -> PlaceholderError {
    PlaceholderError::Plural(message.into())
}

fn skip_space(text: &str, mut i: usize) -> usize {
    while text[i..].starts_with(char::is_whitespace) {
        i += text[i..].chars().next().map_or(1, char::len_utf8);
    }
    i
}

/// When the `{` at byte `open` starts `{name, ...`, the name and the byte after its comma.
pub fn header(text: &str, open: usize) -> Option<(&str, usize)> {
    let start = open + 1;
    let len = text[start..]
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(text.len() - start);
    let name = &text[start..start + len];
    let after = skip_space(text, start + len);
    (is_param_name(name) && text[after..].starts_with(',')).then_some((name, after + 1))
}

/// Parse the block whose header [`header`] matched: `rest` is the byte after the name's comma.
/// Returns the block and the byte after its closing brace.
pub fn parse<'a>(
    text: &'a str,
    name: &'a str,
    rest: usize,
) -> Result<(Plural<'a>, usize), PlaceholderError> {
    let i = skip_space(text, rest);
    let Some(after_kind) = text[i..]
        .strip_prefix("plural")
        .map(|tail| text.len() - tail.len())
    else {
        return Err(plural_error(format!(
            "`{{{name}, ...}}` is not a block: only `{{{name}, plural, ...}}` is supported"
        )));
    };
    let mut i = skip_space(text, after_kind);
    if !text[i..].starts_with(',') {
        return Err(plural_error(format!(
            "`{{{name}, plural` needs a `,` before its branches"
        )));
    }
    i += 1;
    let mut forms: Vec<(&str, Vec<Segment<'a>>)> = Vec::new();
    loop {
        i = skip_space(text, i);
        if text[i..].starts_with('}') {
            i += 1;
            break;
        }
        let len = text[i..]
            .find(|c: char| !c.is_ascii_alphabetic())
            .ok_or_else(|| plural_error(format!("the `{name}` block is not closed")))?;
        let category = &text[i..i + len];
        if !CATEGORIES.contains(&category) {
            return Err(plural_error(format!(
                "`{category}` is not a plural category; use {}",
                CATEGORIES.join(", ")
            )));
        }
        if forms.iter().any(|(c, _)| *c == category) {
            return Err(plural_error(format!(
                "the `{name}` block names `{category}` twice"
            )));
        }
        i = skip_space(text, i + len);
        if !text[i..].starts_with('{') {
            return Err(plural_error(format!(
                "branch `{category}` of `{name}` needs `{{text}}`"
            )));
        }
        let (segments, end) = branch(text, name, i + 1)?;
        forms.push((category, segments));
        i = end;
    }
    if !forms.iter().any(|(c, _)| *c == "other") {
        return Err(plural_error(format!(
            "the `{name}` block has no `other` branch"
        )));
    }
    Ok((Plural { name, forms }, i))
}

/// One branch body from byte `start`: the segments and the byte after its closing brace.
fn branch<'a>(
    text: &'a str,
    name: &'a str,
    start: usize,
) -> Result<(Vec<Segment<'a>>, usize), PlaceholderError> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut literal = String::new();
    let mut i = start;
    let mut run = start;
    let flush = |literal: &mut String, out: &mut Vec<Segment<'a>>| {
        if !literal.is_empty() {
            out.push(Segment::Literal(std::mem::take(literal)));
        }
    };
    while i < bytes.len() {
        match bytes[i] {
            b'}' => {
                literal.push_str(&text[run..i]);
                flush(&mut literal, &mut out);
                return Ok((out, i + 1));
            }
            b'#' => {
                literal.push_str(&text[run..i]);
                flush(&mut literal, &mut out);
                out.push(Segment::Placeholder(name));
                i += 1;
                run = i;
            }
            b'{' => {
                let close = text[i + 1..]
                    .find(['{', '}'])
                    .map(|n| i + 1 + n)
                    .filter(|&n| bytes[n] == b'}')
                    .ok_or_else(|| {
                        plural_error(format!("a branch of `{name}` holds a nested block"))
                    })?;
                let inner = &text[i + 1..close];
                if !is_param_name(inner) {
                    return Err(PlaceholderError::BadName(inner.to_owned()));
                }
                literal.push_str(&text[run..i]);
                flush(&mut literal, &mut out);
                out.push(Segment::Placeholder(inner));
                i = close + 1;
                run = i;
            }
            _ => i += 1,
        }
    }
    Err(plural_error(format!("a branch of `{name}` is not closed")))
}

#[cfg(test)]
mod tests {
    use crate::core::text::{PlaceholderError, Segment, placeholders, plural_names, segments};

    fn lit(s: &str) -> Segment<'_> {
        Segment::Literal(s.to_owned())
    }

    #[test]
    fn a_block_splits_into_branches_with_the_count_as_a_placeholder() {
        let parts = segments("Pushed {n, plural, one {# branch} other {# branches to {r}}}.")
            .expect("a valid block");
        let [
            Segment::Literal(head),
            Segment::Plural(block),
            Segment::Literal(tail),
        ] = parts.as_slice()
        else {
            panic!("{parts:?}");
        };
        assert_eq!((head.as_str(), tail.as_str()), ("Pushed ", "."));
        assert_eq!(block.name, "n");
        assert_eq!(
            block.forms[1],
            (
                "other",
                vec![
                    Segment::Placeholder("n"),
                    lit(" branches to "),
                    Segment::Placeholder("r"),
                ]
            )
        );
        assert_eq!(
            placeholders("{n, plural, one {#} other {# of {r}}}").unwrap(),
            ["n", "r"]
        );
        assert_eq!(plural_names("{n, plural, other {#}} {m}").unwrap(), ["n"]);
    }

    #[test]
    fn malformed_blocks_are_rejected_with_a_reason() {
        for bad in [
            "{n, select, a {x} other {y}}",
            "{n, plural, one {#}}",
            "{n, plural, single {#} other {#}}",
            "{n, plural, one {#} one {#} other {#}}",
            "{n, plural, one {# {m, plural, other {#}}} other {#}}",
            "{n, plural, other {#}",
            "{n, plural other {#}}",
            "{n, plural, other #}",
        ] {
            assert!(
                matches!(segments(bad), Err(PlaceholderError::Plural(_))),
                "{bad}: {:?}",
                segments(bad)
            );
        }
        assert!(matches!(
            segments("{n, plural, other {{1x}}}"),
            Err(PlaceholderError::BadName(_))
        ));
    }

    #[test]
    fn plain_placeholders_and_doubled_braces_still_parse_around_a_block() {
        assert_eq!(
            segments("{{x}} {n, plural, other {#}}}}").unwrap(),
            vec![
                lit("{x} "),
                Segment::Plural(super::Plural {
                    name: "n",
                    forms: vec![("other", vec![Segment::Placeholder("n")])],
                }),
                lit("}"),
            ]
        );
    }
}
