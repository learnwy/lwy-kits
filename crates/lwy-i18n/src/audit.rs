//! The audit keeps UI text in catalogs only. Within `[audit] include`, a file is skipped when
//! the plan reads it as an input (a catalog, title source, or kit/Apple key contract), writes it
//! as an output, or an `[[allow]]` matches it. Every other file fails when it
//!
//! - contains a [`CJK_RANGES`](crate::core::text::CJK_RANGES) character, in any file type;
//! - is a hand-written `*messages*.ts`/`*messages*.tsx` or `*.words.ts`/`*.words.tsx` table;
//! - is a `*.fixture.*` or `*.content.*` file without an `[[allow]]` naming it.
//!
//! An `[[allow]]` exempts the files it matches from all three checks; an `[[allow]]` that
//! matches no file is stale and fails too, so the exceptions only shrink.

use crate::core::text::has_cjk;
use crate::glob;
use crate::project::{MANIFEST, Plan, Project};
use std::fmt;

/// One problem at a path (and line, when it has one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Path relative to the manifest's directory.
    pub path: String,
    /// 1-based line.
    pub line: Option<usize>,
    /// What is wrong and what to do.
    pub message: String,
}

impl Finding {
    /// A finding for a whole file.
    pub fn file(path: &str, message: String) -> Finding {
        Finding {
            path: path.to_owned(),
            line: None,
            message,
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.path, self.message),
            None => write!(f, "{}: {}", self.path, self.message),
        }
    }
}

fn name_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, n)| n)
}

fn is_ts(name: &str) -> bool {
    name.ends_with(".ts") || name.ends_with(".tsx")
}

/// Why a file name alone fails, if it does.
fn name_problem(name: &str) -> Option<String> {
    let stem = name.trim_end_matches(".tsx").trim_end_matches(".ts");
    if is_ts(name) && (name.contains("messages") || stem.ends_with(".words")) {
        return Some(
            "a hand-written translation table; move its text to a `<name>.strings.json` \
             catalog and import the generated `<name>.strings` module"
                .to_owned(),
        );
    }
    if name.contains(".fixture.") || name.contains(".content.") {
        return Some(format!(
            "a fixture or content file needs an [[allow]] in {MANIFEST} with its class and reason"
        ));
    }
    None
}

/// The first line holding CJK text and how many lines do.
fn cjk_lines(text: &str) -> Option<(usize, usize)> {
    let mut first = None;
    let mut count = 0;
    for (i, line) in text.lines().enumerate() {
        if has_cjk(line) {
            first.get_or_insert(i + 1);
            count += 1;
        }
    }
    first.map(|line| (line, count))
}

/// Audit the project's files.
pub fn audit(project: &Project, plan: &Plan) -> Vec<Finding> {
    let mut findings = Vec::new();
    let allows = &project.manifest.allow;
    for (i, allow) in allows.iter().enumerate() {
        if glob::select(&allow.paths, &project.files).is_empty() {
            findings.push(Finding::file(
                MANIFEST,
                format!(
                    "[[allow]] #{} ({}) matches no file; remove it",
                    i + 1,
                    allow.reason
                ),
            ));
        }
    }
    let exempt = |path: &str| {
        plan.outputs.iter().any(|o| o.path == path)
            || plan.inputs.iter().any(|p| p == path)
            || allows.iter().any(|a| glob::matches_any(&a.paths, path))
    };
    for path in glob::select(&project.manifest.audit.include, &project.files) {
        if exempt(path) {
            continue;
        }
        if let Some(problem) = name_problem(name_of(path)) {
            findings.push(Finding::file(path, problem));
        }
        // Unreadable or non-UTF-8 files (images, fonts, deleted paths) hold no source text.
        let Ok(text) = std::fs::read_to_string(project.root.join(path)) else {
            continue;
        };
        if let Some((line, count)) = cjk_lines(&text) {
            findings.push(Finding {
                path: path.to_owned(),
                line: Some(line),
                message: format!(
                    "CJK text on {count} line(s); UI text belongs in a catalog, and other \
                     content needs an [[allow]] in {MANIFEST}"
                ),
            });
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_written_tables_and_unallowed_fixtures_fail_by_name() {
        for name in [
            "feature.messages.ts",
            "messages.ts",
            "page-messages.tsx",
            "utilities.words.ts",
            "a.fixture.json",
            "lesson.content.md",
        ] {
            assert!(name_problem(name).is_some(), "{name}");
        }
        for name in [
            "feature.strings.ts",
            "messages.md",
            "words.ts",
            "use-messages.rs",
            "a.ts",
        ] {
            assert!(name_problem(name).is_none(), "{name}");
        }
    }

    #[test]
    fn cjk_lines_report_the_first_line_and_the_count() {
        assert_eq!(cjk_lines("a\nb 中\nc\n（d）\n"), Some((2, 2)));
        assert_eq!(cjk_lines("plain\n"), None);
    }
}
