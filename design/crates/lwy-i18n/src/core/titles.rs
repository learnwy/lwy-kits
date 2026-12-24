//! Titles owned by keyed TOML files: each item of the configured array of tables (`[[features]]`
//! in a `package.toml`) contributes the key `feature.<id>` with the texts of its
//! `title = { en = "...", zh-Hans = "..." }`. The TOML file stays the one owner of a title; the
//! generator only reads it.

use crate::core::manifest::Titles;
use crate::core::table::{Row, Table};
use crate::core::text::{self, is_key};

/// The title rows of one TOML file (`origin` names it in messages).
pub fn title_rows(config: &Titles, toml_text: &str, origin: &str) -> Result<Vec<Row>, Vec<String>> {
    let doc: toml::Table = toml_text
        .parse()
        .map_err(|e| vec![format!("{origin}: not TOML: {e}")])?;
    let Some(items) = doc.get(&config.table) else {
        return Ok(Vec::new());
    };
    let Some(items) = items.as_array() else {
        return Err(vec![format!(
            "{origin}: `{}` is not an array of tables",
            config.table
        )]);
    };
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let at = format!("{origin}: {}[{i}]", config.table);
        let Some(id) = item.get(&config.id).and_then(toml::Value::as_str) else {
            errors.push(format!("{at}: no string `{}`", config.id));
            continue;
        };
        let Some(texts) = item.get(&config.text) else {
            continue;
        };
        let Some(texts) = texts.as_table() else {
            errors.push(format!(
                "{at}: `{}` is not a table of languages",
                config.text
            ));
            continue;
        };
        let key = config.key.replace("{id}", id);
        if !is_key(&key) {
            errors.push(format!("{at}: key `{key}` does not match the key format"));
            continue;
        }
        let mut row_texts = Vec::new();
        for lang in &config.languages {
            match texts.get(lang).and_then(toml::Value::as_str) {
                Some(t) if !t.trim().is_empty() => row_texts.push((lang.clone(), t.to_owned())),
                _ => errors.push(format!("{at}: `{key}` has no `{lang}` text")),
            }
        }
        for lang in texts.keys().filter(|l| !config.languages.contains(l)) {
            errors.push(format!("{at}: `{key}` has unlisted language `{lang}`"));
        }
        if row_texts.len() != config.languages.len() {
            continue;
        }
        if row_texts
            .iter()
            .any(|(_, t)| text::has_placeholder_syntax(t))
        {
            errors.push(format!(
                "{at}: `{key}`: a title has no placeholders or braces"
            ));
            continue;
        }
        rows.push(Row {
            key,
            texts: row_texts,
            params: Vec::new(),
            note: None,
            keep: true,
            origin: origin.to_owned(),
        });
    }
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

/// Append title rows to `table`, refusing a second owner of a key.
pub fn extend_with_titles(
    table: &mut Table,
    config: &Titles,
    rows: Vec<Row>,
) -> Result<(), Vec<String>> {
    let errors: Vec<String> = rows
        .into_iter()
        .filter_map(|row| table.push(row, (&config.source, &config.languages)).err())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests;
