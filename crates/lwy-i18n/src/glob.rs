//! Path globs for the manifest: `**` matches any number of whole path segments, `*` any run of
//! characters within a segment, and `?` one character. Paths use `/` and are relative to the
//! manifest's directory.

/// Whether `path` matches `pattern`.
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    segments(&pattern, &path)
}

/// Whether `path` matches any of `patterns`.
pub fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|p| matches(p, path))
}

/// The members of `files` that match any of `patterns`, in `files` order.
pub fn select<'a>(patterns: &[String], files: &'a [String]) -> Vec<&'a str> {
    files
        .iter()
        .filter(|f| matches_any(patterns, f))
        .map(String::as_str)
        .collect()
}

fn segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| segments(rest, &path[skip..])),
        Some((first, rest)) => path
            .split_first()
            .is_some_and(|(seg, tail)| segment(first, seg) && segments(rest, tail)),
    }
}

fn segment(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    // Iterative wildcard match with one backtrack point for the last `*`.
    let (mut pi, mut ti) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while ti < t.len() {
        match p.get(pi) {
            Some('*') => {
                star = Some((pi, ti));
                pi += 1;
            }
            Some(&c) if c == '?' || c == t[ti] => {
                pi += 1;
                ti += 1;
            }
            _ => match star {
                Some((sp, st)) => {
                    pi = sp + 1;
                    ti = st + 1;
                    star = Some((sp, st + 1));
                }
                None => return false,
            },
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_star_spans_any_number_of_segments() {
        assert!(matches("src/**/*.strings.json", "src/a.strings.json"));
        assert!(matches("src/**/*.strings.json", "src/a/b/c.strings.json"));
        assert!(!matches("src/**/*.strings.json", "lib/a.strings.json"));
        assert!(matches("**", "any/path/at/all"));
        assert!(matches("docs/**", "docs/a.md"));
    }

    #[test]
    fn star_and_question_mark_stay_within_one_segment() {
        assert!(matches(
            "packages/*/package.toml",
            "packages/web/package.toml"
        ));
        assert!(!matches(
            "packages/*/package.toml",
            "packages/a/b/package.toml"
        ));
        assert!(matches("a?c.ts", "abc.ts"));
        assert!(!matches("a?c.ts", "ac.ts"));
        assert!(matches("*messages*.ts", "page-messages.ts"));
        assert!(matches("*.*.json", "a.strings.json"));
        assert!(!matches("*.ts", "a.tsx"));
    }

    #[test]
    fn select_keeps_input_order() {
        let files = vec!["b.ts".to_owned(), "a.md".to_owned(), "a.ts".to_owned()];
        assert_eq!(select(&["*.ts".to_owned()], &files), ["b.ts", "a.ts"]);
    }
}
