//! `lwy-i18n check`: every generated file equals a fresh render, the audit passes, and no key is
//! unused. A web key is used when a source names its stable dotted id as a string literal; an
//! Apple key when a source names its accessor (`.<memberName>`) or the key itself, or a kit
//! contract of its catalog lists it; a kit contract key when a kit source names its case
//! (`.<memberName>`). `keep: true` exempts a key built at run time. An English source text that
//! writes a plural as `(s)` fails unless the baseline lists it ([`crate::core::plural_suffix`]).

use crate::audit::{Finding, audit};
use crate::project::{Plan, Project};
use crate::render::render_swift::member_name;
use std::collections::BTreeMap;

/// Generated files that are missing or differ from a fresh render.
pub fn stale(project: &Project, plan: &Plan) -> Vec<Finding> {
    plan.outputs
        .iter()
        .filter(|o| project.read(&o.path).ok().as_deref() != Some(o.text.as_str()))
        .map(|o| {
            Finding::file(
                &o.path,
                format!(
                    "stale: differs from a fresh render of {}; run `make i18n`",
                    o.from
                ),
            )
        })
        .collect()
}

/// The ways a TypeScript or JavaScript source can spell `text` as a string literal.
fn literal_forms(text: &str) -> [String; 3] {
    let single = text.replace('\\', "\\\\").replace('\'', "\\'");
    let double = crate::core::text::json_string(text);
    [format!("'{single}'"), double, format!("`{text}`")]
}

/// Whether `source` names `.member` as a whole identifier.
fn names_member(source: &str, member: &str) -> bool {
    let needle = format!(".{member}");
    source.match_indices(&needle).any(|(at, _)| {
        !source[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Read every file matching `globs` once, skipping generated outputs.
fn sources<'a>(
    project: &Project,
    plan: &Plan,
    globs: &[String],
    cache: &'a mut BTreeMap<String, String>,
) -> Vec<&'a str> {
    let paths: Vec<String> = project
        .select(globs)
        .into_iter()
        .filter(|p| !plan.outputs.iter().any(|o| o.path == *p))
        .collect();
    for path in &paths {
        if !cache.contains_key(path) {
            let text = project.read(path).unwrap_or_default();
            cache.insert(path.clone(), text);
        }
    }
    paths
        .iter()
        .filter_map(|p| cache.get(p).map(String::as_str))
        .collect()
}

/// Keys no source uses.
pub fn unused(project: &Project, plan: &Plan) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut cache = BTreeMap::new();
    for web in plan.web.iter().filter(|w| !w.sources.is_empty()) {
        let texts: Vec<String> = sources(project, plan, &web.sources, &mut cache)
            .into_iter()
            .map(str::to_owned)
            .collect();
        for entry in web.catalog.entries.iter().filter(|e| !e.keep) {
            // A web key is used when a source names its stable dotted id as a string literal.
            let forms = literal_forms(&entry.id);
            if !texts
                .iter()
                .any(|t| forms.iter().any(|f| t.contains(f.as_str())))
            {
                findings.push(Finding::file(
                    &web.path,
                    format!(
                        "key `{}` is used by no source; remove it, or mark it `\"keep\": true` \
                         when its id is chosen at run time",
                        entry.id
                    ),
                ));
            }
        }
    }
    for apple in plan.apple.iter().filter(|a| !a.sources.is_empty()) {
        let texts: Vec<String> = sources(project, plan, &apple.sources, &mut cache)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let used_by_kit = |key: &str| apple.contract_keys.iter().any(|k| k == key);
        for row in apple
            .table
            .rows
            .iter()
            .filter(|r| !r.keep && !used_by_kit(&r.key))
        {
            let member = member_name(&row.key);
            let quoted = format!("\"{}\"", row.key);
            if !texts
                .iter()
                .any(|t| names_member(t, &member) || t.contains(&quoted))
            {
                findings.push(Finding::file(
                    &apple.path,
                    format!("key `{}` is used by no source ({})", row.key, row.origin),
                ));
            }
        }
    }
    for kit in plan.kits.iter().filter(|k| !k.sources.is_empty()) {
        let texts: Vec<String> = sources(project, plan, &kit.sources, &mut cache)
            .into_iter()
            .map(str::to_owned)
            .collect();
        for key in &kit.keys {
            let member = member_name(key);
            if !texts.iter().any(|t| names_member(t, &member)) {
                findings.push(Finding::file(
                    &kit.path,
                    format!("key `{key}` is named by no kit source (`.{member}`); remove it"),
                ));
            }
        }
    }
    findings
}

/// Source/translation tuples repeated across at least `min_catalogs` distinct web catalogs,
/// candidates for promotion to shared `common.*` keys.
pub fn duplicate_values(plan: &Plan, min_catalogs: usize) -> Vec<Finding> {
    let threshold = min_catalogs.max(2);
    let mut by_texts: BTreeMap<Vec<(String, String)>, Vec<(String, String)>> = BTreeMap::new();
    for web in &plan.web {
        for entry in &web.catalog.entries {
            if entry.texts.is_empty() {
                continue;
            }
            let bucket = by_texts.entry(entry.texts.clone()).or_default();
            if !bucket.iter().any(|(path, _)| path == &web.path) {
                bucket.push((web.path.clone(), entry.id.clone()));
            }
        }
    }
    let mut findings = Vec::new();
    for (texts, locations) in by_texts {
        if locations.len() < threshold {
            continue;
        }
        let sample = texts.first().map_or("", |(_, value)| value.as_str());
        let sites: Vec<String> = locations
            .iter()
            .map(|(path, id)| format!("{path}:{id}"))
            .collect();
        findings.push(Finding::file(
            &locations[0].0,
            format!(
                "duplicate value {sample:?} repeated across {} catalogs ({}); consider a shared `common.*` key",
                locations.len(),
                sites.join(", ")
            ),
        ));
    }
    findings
}

/// Every check: stale outputs, the audit, unused keys, and the plural-suffix rule.
pub fn check(project: &Project, plan: &Plan) -> Vec<Finding> {
    let mut findings = stale(project, plan);
    findings.extend(audit(project, plan));
    findings.extend(unused(project, plan));
    findings.extend(crate::core::plural_suffix::check(project, plan));
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_forms_cover_each_quote_style() {
        let [single, double, back] = literal_forms("It's \"fine\"");
        assert_eq!(single, r#"'It\'s "fine"'"#);
        assert_eq!(double, r#""It's \"fine\"""#);
        assert_eq!(back, "`It's \"fine\"`");
    }

    #[test]
    fn member_names_match_whole_identifiers() {
        assert!(names_member("Text(LwyStrings.menuQuit)", "menuQuit"));
        assert!(!names_member("Text(LwyStrings.menuQuitAll)", "menuQuit"));
        assert!(names_member("x.menuQuit\n", "menuQuit"));
    }

    #[test]
    fn duplicate_values_flags_tuples_repeated_across_catalogs() {
        let parse = |json: &str| crate::Catalog::parse(json).unwrap();
        let make = |path: &str, key: &str, en: &str, zh: &str| crate::project::WebCatalog {
            path: path.into(),
            catalog: parse(&format!(
                r#"{{"version":2,"source":"en","languages":["en","zh-Hans"],"strings":{{"{key}":{{"en":"{en}","zh-Hans":"{zh}"}}}}}}"#
            )),
            sources: Vec::new(),
        };
        let plan = Plan {
            web: vec![
                make("a.strings.json", "cancel", "Cancel", "取消"),
                make("b.strings.json", "close", "Cancel", "取消"),
                make("c.strings.json", "dismiss", "Cancel", "取消"),
                make("d.strings.json", "unique", "Save", "保存"),
            ],
            ..Plan::default()
        };
        let findings = duplicate_values(&plan, 3);
        assert_eq!(findings.len(), 1);
        assert!(
            findings[0]
                .to_string()
                .contains("repeated across 3 catalogs")
        );
    }
}
