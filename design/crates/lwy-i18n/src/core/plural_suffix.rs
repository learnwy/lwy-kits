//! The plural-suffix rule: an English source text never writes a plural as `file(s)` or
//! `match(es)`; it uses a plural block (`{count, plural, one {# file} other {# files}}`, see
//! [`crate::core::plural`]), which reads correctly for one and for many and lets each language choose
//! its own forms.
//!
//! Existing hits are listed in the baseline, [`BASELINE`] beside `i18n.toml`, one
//! `<catalog path>\t<key>` per line (`#` starts a comment). A hit missing from the baseline
//! fails, and so does a baseline line that is no longer a hit, so the baseline only shrinks.
//! There is no command that writes it: a new hit is fixed, not listed.

use crate::audit::Finding;
use crate::project::{Plan, Project};

/// The baseline's file name, beside the manifest.
pub const BASELINE: &str = "i18n-plural-baseline.txt";

/// A source text that writes a plural suffix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The catalog, relative to the manifest's directory.
    pub path: String,
    /// The key within the catalog.
    pub key: String,
    /// The source text.
    pub text: String,
}

/// Whether `text` writes a plural as a letter followed by `(s)` or `(es)`.
pub fn has_plural_suffix(text: &str) -> bool {
    ["(s)", "(es)"].iter().any(|suffix| {
        text.match_indices(suffix).any(|(at, _)| {
            text[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphabetic())
        })
    })
}

/// Every hit in the catalogs the plan read whose source language is English.
pub fn hits(project: &Project, plan: &Plan) -> Vec<Hit> {
    let mut found = Vec::new();
    for path in plan.inputs.iter().filter(|p| p.ends_with(".json")) {
        // Inputs that are not catalogs (kit key contracts) hold no source text.
        let Ok(catalog) = project.catalog(path) else {
            continue;
        };
        if catalog.source != "en" && !catalog.source.starts_with("en-") {
            continue;
        }
        for entry in &catalog.entries {
            let text = entry.text(&catalog.source);
            if has_plural_suffix(text) {
                found.push(Hit {
                    path: path.clone(),
                    key: entry.id.clone(),
                    text: text.to_owned(),
                });
            }
        }
    }
    found
}

/// The baseline's `(path, key)` lines; a missing file is an empty baseline.
pub fn parse_baseline(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| match line.split_once('\t') {
            Some((path, key)) => (path.trim().to_owned(), key.trim().to_owned()),
            None => (line.to_owned(), String::new()),
        })
        .collect()
}

/// Hits outside the baseline, and baseline lines that are no longer hits.
pub fn check(project: &Project, plan: &Plan) -> Vec<Finding> {
    let baseline = parse_baseline(&project.read(BASELINE).unwrap_or_default());
    compare(&hits(project, plan), &baseline)
}

/// [`check`] over known hits and baseline lines.
pub fn compare(hits: &[Hit], baseline: &[(String, String)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for hit in hits {
        if !baseline
            .iter()
            .any(|(p, k)| *p == hit.path && *k == hit.key)
        {
            findings.push(Finding::file(
                &hit.path,
                format!(
                    "key `{}` (\"{}\") writes a plural as `(s)`; use a plural block, \
                     `{{count, plural, one {{# item}} other {{# items}}}}`",
                    hit.key, hit.text
                ),
            ));
        }
    }
    for (path, key) in baseline {
        if !hits.iter().any(|h| h.path == *path && h.key == *key) {
            findings.push(Finding::file(
                BASELINE,
                format!(
                    "`{path}\t{key}` is no longer a plural-suffix hit; remove the line \
                     (the baseline only shrinks)"
                ),
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(path: &str, key: &str) -> Hit {
        Hit {
            path: path.into(),
            key: key.into(),
            text: "{count} file(s)".into(),
        }
    }

    #[test]
    fn a_letter_then_s_or_es_in_parentheses_is_a_plural_suffix() {
        for text in ["{n} file(s)", "{n} match(es) found", "Pushed branch(es)."] {
            assert!(has_plural_suffix(text), "{text}");
        }
        for text in [
            "{n, plural, one {# file} other {# files}}",
            "Size (s)",
            "(s) alone",
            "Save (es)",
            "files",
        ] {
            assert!(!has_plural_suffix(text), "{text}");
        }
    }

    #[test]
    fn a_hit_outside_the_baseline_fails_and_a_listed_one_passes() {
        let hits = [
            hit("a.strings.json", "count"),
            hit("b.strings.json", "files"),
        ];
        let baseline = parse_baseline("# grandfathered\n\na.strings.json\tcount\n");
        let findings = compare(&hits, &baseline);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].path, "b.strings.json");
        assert!(findings[0].message.contains("key `files`"));
        let all = parse_baseline("a.strings.json\tcount\nb.strings.json\tfiles\n");
        assert!(compare(&hits, &all).is_empty());
    }

    #[test]
    fn a_stale_baseline_line_fails_so_the_baseline_only_shrinks() {
        let findings = compare(&[], &parse_baseline("a.strings.json\tcount\n"));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].path, BASELINE);
        assert!(
            findings[0]
                .message
                .contains("no longer a plural-suffix hit")
        );
    }
}
