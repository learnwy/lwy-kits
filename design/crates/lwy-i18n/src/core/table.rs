//! Keyed rows: what the keyed outputs (the single module, xcstrings, Swift accessors) render.
//! Catalog entries and `[[titles]]` items both become rows, and one table never has two owners
//! for a key.

use crate::core::catalog::{Catalog, ParamKind};

/// One key with its texts.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The full key (`<namespace>.<id>`, or an Apple key).
    pub key: String,
    /// Text per language, in the table's language order.
    pub texts: Vec<(String, String)>,
    /// Placeholders with their types, in order of first appearance in the source text.
    pub params: Vec<(String, ParamKind)>,
    /// Translator note.
    pub note: Option<String>,
    /// Exempt from the unused-key check.
    pub keep: bool,
    /// Where the row came from, for messages.
    pub origin: String,
}

impl Row {
    /// The text in `lang`.
    pub fn text(&self, lang: &str) -> &str {
        self.texts
            .iter()
            .find(|(l, _)| l == lang)
            .map_or("", |(_, t)| t.as_str())
    }
}

/// Rows sharing one source language and language list.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The source language.
    pub source: String,
    /// Every language, in order.
    pub languages: Vec<String>,
    /// The rows in source order.
    pub rows: Vec<Row>,
}

/// How a catalog entry is keyed in a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keying {
    /// `<namespace>.<id>`.
    Catalog,
    /// The entry's `apple` keys when it has any, else `<namespace>.<id>`.
    Apple,
}

impl Table {
    /// An empty table.
    pub fn new(source: &str, languages: &[String]) -> Table {
        Table {
            source: source.to_owned(),
            languages: languages.to_vec(),
            rows: Vec::new(),
        }
    }

    /// The row for `key`.
    pub fn get(&self, key: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.key == key)
    }

    /// Append `row`, refusing a second owner of its key or a different language set.
    pub fn push(&mut self, row: Row, languages: (&str, &[String])) -> Result<(), String> {
        if languages.0 != self.source || languages.1 != self.languages.as_slice() {
            return Err(format!(
                "{}: languages {} ({} first) differ from {} ({} first) in the same output",
                row.origin,
                languages.1.join(", "),
                languages.0,
                self.languages.join(", "),
                self.source
            ));
        }
        if let Some(other) = self.get(&row.key) {
            return Err(format!(
                "key `{}` has two owners: {} and {}",
                row.key, other.origin, row.origin
            ));
        }
        self.rows.push(row);
        Ok(())
    }

    /// Append every entry of `catalog` (read from `origin`).
    pub fn extend(
        &mut self,
        catalog: &Catalog,
        origin: &str,
        keying: Keying,
    ) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        for entry in &catalog.entries {
            let keys = match keying {
                Keying::Apple if !entry.apple.is_empty() => entry.apple.clone(),
                _ => vec![catalog.key(entry)],
            };
            for key in keys {
                let row = Row {
                    key,
                    texts: entry.texts.clone(),
                    params: entry.params.clone(),
                    note: entry.note.clone(),
                    keep: entry.keep,
                    origin: origin.to_owned(),
                };
                if let Err(e) = self.push(row, (&catalog.source, &catalog.languages)) {
                    errors.push(e);
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[cfg(test)]
mod tests;
