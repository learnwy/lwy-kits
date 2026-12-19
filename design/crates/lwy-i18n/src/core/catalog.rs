//! The i18n source catalog: `<name>.strings.json` beside the module it serves, or a repository
//! catalog such as lwy's `design/strings.json`.
//!
//! ```json
//! { "version": 2, "source": "en", "languages": ["en", "zh-Hans"],
//!   "namespace": "utilities", "export": "utilityMessages", "include": ["registry/registry.strings.json"],
//!   "strings": { "copy.failed": { "en": "Copy failed: {reason}", "zh-Hans": "复制失败：{reason}",
//!                                 "params": { "reason": "string" }, "note": "...",
//!                                 "apple": "legacy.key", "keep": true } } }
//! ```
//!
//! Version 1 files (`version, source, languages, strings{ key: { lang: text } }`) are the same
//! shape without the optional fields and parse unchanged. Every key carries every listed
//! language with non-empty text; there is no fallback to the source text.

mod error;
mod ordered;
#[cfg(test)]
mod tests;

pub use error::{CatalogError, CatalogErrors};
pub use ordered::Ordered;

use crate::core::text::{self, is_key};
use serde::Deserialize;
use serde_json::Value;

/// The type of a `{name}` placeholder's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// Text, inserted as is (`%N$@` on Apple). The type of an undeclared placeholder.
    String,
    /// An integer, formatted for the locale (`%N$lld` on Apple).
    Int,
    /// A number, formatted for the locale (`%N$@` with a formatted value on Apple).
    Number,
}

impl ParamKind {
    fn parse(name: &str) -> Option<ParamKind> {
        match name {
            "string" => Some(ParamKind::String),
            "int" => Some(ParamKind::Int),
            "number" => Some(ParamKind::Number),
            _ => None,
        }
    }
}

/// One key and its texts.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The key within the catalog (without the namespace).
    pub id: String,
    /// Text per language, in the catalog's `languages` order.
    pub texts: Vec<(String, String)>,
    /// Each placeholder of the source text with its type, in order of first appearance.
    pub params: Vec<(String, ParamKind)>,
    /// A note for translators (the xcstrings `comment`).
    pub note: Option<String>,
    /// Apple catalog keys this entry is published under instead of its own key (legacy Apple keys
    /// and Info.plist keys).
    pub apple: Vec<String>,
    /// Kept although no source file names it (a key built at run time).
    pub keep: bool,
}

impl Entry {
    /// The text in `lang`; validation guarantees every listed language is present.
    pub fn text(&self, lang: &str) -> &str {
        self.texts
            .iter()
            .find(|(l, _)| l == lang)
            .map_or("", |(_, t)| t.as_str())
    }
}

/// A validated catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog {
    /// Format version (1 or 2).
    pub version: u32,
    /// The language each key's authoritative text is written in.
    pub source: String,
    /// Every language each key carries, in order.
    pub languages: Vec<String>,
    /// Prefix of every key in shared outputs (`<namespace>.<id>`).
    pub namespace: Option<String>,
    /// The generated TypeScript module's export name.
    pub export: Option<String>,
    /// Catalogs, relative to this one, whose dictionaries the TypeScript module spreads first.
    pub include: Vec<String>,
    /// The keys in source order.
    pub entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog {
    version: u32,
    source: String,
    languages: Vec<String>,
    #[serde(default)]
    namespace: Option<String>,
    #[serde(default)]
    export: Option<String>,
    #[serde(default)]
    include: Vec<String>,
    strings: Ordered<Ordered<Value>>,
}

impl Catalog {
    /// Parse and validate a catalog.
    pub fn parse(json: &str) -> Result<Catalog, CatalogErrors> {
        let raw: RawCatalog =
            serde_json::from_str(json).map_err(|e| CatalogErrors(vec![CatalogError::Json(e)]))?;
        let mut errors = Vec::new();
        if raw.version != 1 && raw.version != 2 {
            errors.push(CatalogError::Version(raw.version));
        }
        if !raw.languages.contains(&raw.source) {
            errors.push(CatalogError::SourceNotListed(raw.source.clone()));
        }
        for (i, lang) in raw.languages.iter().enumerate() {
            if raw.languages[..i].contains(lang) {
                errors.push(CatalogError::DuplicateLanguage(lang.clone()));
            }
        }
        if let Some(ns) = raw.namespace.as_ref().filter(|ns| !is_key(ns)) {
            errors.push(CatalogError::BadNamespace(ns.clone()));
        }
        if let Some(name) = raw.export.as_ref().filter(|n| !text::is_param_name(n)) {
            errors.push(CatalogError::BadExport(name.clone()));
        }
        let entries = raw
            .strings
            .0
            .into_iter()
            .filter_map(|(id, fields)| entry(&id, fields, &raw.source, &raw.languages, &mut errors))
            .collect();
        if !errors.is_empty() {
            return Err(CatalogErrors(errors));
        }
        Ok(Catalog {
            version: raw.version,
            source: raw.source,
            languages: raw.languages,
            namespace: raw.namespace,
            export: raw.export,
            include: raw.include,
            entries,
        })
    }

    /// The key an entry has in a shared output: `<namespace>.<id>`, or the id alone.
    pub fn key(&self, entry: &Entry) -> String {
        match &self.namespace {
            Some(ns) => format!("{ns}.{}", entry.id),
            None => entry.id.clone(),
        }
    }

    /// An entry by id.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

/// Build one entry, recording its problems; `None` when it has any.
fn entry(
    id: &str,
    fields: Ordered<Value>,
    source: &str,
    languages: &[String],
    errors: &mut Vec<CatalogError>,
) -> Option<Entry> {
    let before = errors.len();
    let key = || id.to_owned();
    if !is_key(id) {
        errors.push(CatalogError::BadKey(key()));
    }
    let mut entry = Entry {
        id: id.to_owned(),
        texts: Vec::new(),
        params: Vec::new(),
        note: None,
        apple: Vec::new(),
        keep: false,
    };
    let mut declared: Option<Vec<(String, ParamKind)>> = None;
    // Languages whose text was present but rejected, so they are not also reported missing.
    let mut reported: Vec<String> = Vec::new();
    let bad = |field: &'static str, expected: &'static str| CatalogError::BadField {
        key: key(),
        field,
        expected,
    };
    for (name, value) in fields.0 {
        match name.as_str() {
            "note" => match value {
                Value::String(s) => entry.note = Some(s),
                _ => errors.push(bad("note", "a string")),
            },
            "keep" => match value {
                Value::Bool(b) => entry.keep = b,
                _ => errors.push(bad("keep", "a boolean")),
            },
            "apple" => match value {
                Value::String(s) => entry.apple = vec![s],
                Value::Array(items) if items.iter().all(Value::is_string) => {
                    entry.apple = items
                        .into_iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect();
                }
                _ => errors.push(bad("apple", "a string or an array of strings")),
            },
            "params" => match value {
                Value::Object(map) => {
                    let mut list = Vec::new();
                    for (param, kind) in map {
                        match kind.as_str().and_then(ParamKind::parse) {
                            Some(kind) => list.push((param, kind)),
                            None => errors.push(CatalogError::ParamKind {
                                key: key(),
                                name: param,
                                kind: kind.to_string().trim_matches('"').to_owned(),
                            }),
                        }
                    }
                    declared = Some(list);
                }
                _ => errors.push(bad("params", "an object of parameter types")),
            },
            lang if languages.iter().any(|l| l == lang) => match value {
                Value::String(s) if s.trim().is_empty() => {
                    errors.push(CatalogError::EmptyText {
                        key: key(),
                        lang: name.clone(),
                    });
                    reported.push(name);
                }
                Value::String(s) => entry.texts.push((name, s)),
                _ => {
                    errors.push(bad("text", "a string"));
                    reported.push(name);
                }
            },
            _ => errors.push(CatalogError::UnlistedLanguage {
                key: key(),
                lang: name,
            }),
        }
    }
    for lang in languages {
        if !entry.texts.iter().any(|(l, _)| l == lang) && !reported.contains(lang) {
            errors.push(CatalogError::MissingText {
                key: key(),
                lang: lang.clone(),
            });
        }
    }
    entry
        .texts
        .sort_by_key(|(l, _)| languages.iter().position(|x| x == l));
    if errors.len() == before {
        check_placeholders(&mut entry, source, declared, errors);
    }
    (errors.len() == before).then_some(entry)
}

/// Placeholder grammar in every text, parity with the source text, and the `params` declaration.
fn check_placeholders(
    entry: &mut Entry,
    source: &str,
    declared: Option<Vec<(String, ParamKind)>>,
    errors: &mut Vec<CatalogError>,
) {
    let mut names: Vec<(String, Vec<String>)> = Vec::new();
    for (lang, text) in &entry.texts {
        match text::placeholders(text) {
            Ok(found) => names.push((lang.clone(), found.into_iter().map(str::to_owned).collect())),
            Err(error) => errors.push(CatalogError::Placeholder {
                key: entry.id.clone(),
                lang: lang.clone(),
                error,
            }),
        }
    }
    let Some(used) = names
        .iter()
        .find(|(l, _)| l == source)
        .map(|(_, n)| n.clone())
    else {
        return;
    };
    let sorted = |list: &[String]| {
        let mut list = list.to_vec();
        list.sort();
        list
    };
    for (lang, found) in &names {
        if sorted(found) != sorted(&used) {
            errors.push(CatalogError::PlaceholderParity {
                key: entry.id.clone(),
                lang: lang.clone(),
                expected: used.join(", "),
                found: found.join(", "),
            });
        }
    }
    let declared = declared.unwrap_or_default();
    let declared_names: Vec<String> = declared.iter().map(|(n, _)| n.clone()).collect();
    if !declared.is_empty() && sorted(&declared_names) != sorted(&used) {
        errors.push(CatalogError::ParamDeclaration {
            key: entry.id.clone(),
            declared: declared_names.join(", "),
            used: used.join(", "),
        });
        return;
    }
    // A plural block's selector is a count: `int` unless declared, and never anything else.
    let selectors: Vec<String> = entry
        .texts
        .iter()
        .filter_map(|(_, t)| text::plural_names(t).ok())
        .flatten()
        .map(str::to_owned)
        .collect();
    let default_kind = |name: &str| {
        if selectors.iter().any(|s| s == name) {
            ParamKind::Int
        } else {
            ParamKind::String
        }
    };
    entry.params = used
        .into_iter()
        .map(|name| {
            let kind = declared
                .iter()
                .find(|(n, _)| *n == name)
                .map_or_else(|| default_kind(&name), |(_, k)| *k);
            (name, kind)
        })
        .collect();
    for (name, _) in entry
        .params
        .iter()
        .filter(|(n, k)| *k != ParamKind::Int && selectors.contains(n))
    {
        errors.push(CatalogError::PluralKind {
            key: entry.id.clone(),
            name: name.clone(),
        });
    }
}
