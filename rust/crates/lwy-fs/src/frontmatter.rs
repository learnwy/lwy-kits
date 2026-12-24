//! Frontmatter normalization + structured writes: everything goes through `serde_yaml::Value`,
//! **never typed emit**.
//!
//! **Why a Value round trip instead of typed struct emit**: `#[serde(flatten)]` in a typed
//! struct triggers a flatten serialization bug in serde_yaml 0.9 - it drops nested fields,
//! collapses sequences into maps, and pollutes other fields of the same structure. The Value
//! round trip keeps every key, including keys no typed model knows about, and is idempotent.
//! YAML comments and presentation style are not preserved; the body is.
//!
//! - `normalize_document`: split -> Value round trip of the frontmatter -> re-attach the
//!   original body (preserved byte for byte).
//! - Write operations (`append_to_sequence` etc.): edit `Value::Mapping` directly (structured,
//!   not string concatenation), then emit.
//! - Typed structs belong to the read side (projection / value validation) and take no part in
//!   emit.

use crate::document::{SplitError, join_document, split_document};
use serde_yaml::{Mapping, Value};

/// Why a frontmatter read or edit failed. A failed edit never returns partial output.
#[derive(Debug, thiserror::Error)]
pub enum EmitError {
    /// The document has no complete `---` frontmatter fence.
    #[error("split: {0}")]
    Split(#[from] SplitError),
    /// The frontmatter is not valid YAML.
    #[error("yaml parse: {0}")]
    Parse(String),
    /// The edited value could not be serialized.
    #[error("yaml emit: {0}")]
    Emit(String),
    /// The frontmatter (or an intermediate key of a nested path) is not a mapping.
    #[error("frontmatter is not a mapping")]
    NotMapping,
    /// A key that the edit requires is absent.
    #[error("expected key `{0}` not found")]
    NoKey(String),
}

/// Parse frontmatter yaml text into a `Value` (keeping all fields and their order).
pub fn parse_frontmatter(fm: &str) -> Result<Value, EmitError> {
    serde_yaml::from_str(fm).map_err(|e| EmitError::Parse(e.to_string()))
}

/// Emit a `Value` back to canonical yaml text (uniform serde_yaml style, trailing newline
/// included).
pub fn emit_value(v: &Value) -> Result<String, EmitError> {
    serde_yaml::to_string(v).map_err(|e| EmitError::Emit(e.to_string()))
}

/// Whole-document normalization: split -> Value round trip of the frontmatter -> re-attach the
/// original body (body preserved byte for byte).
/// No type parameter - identical for every document class; Value keeps every field.
pub fn normalize_document(content: &str) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let v = parse_frontmatter(&doc.frontmatter)?;
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// Get the top-level frontmatter Mapping (mutable) for write operations.
fn as_mapping_mut(v: &mut Value) -> Result<&mut Mapping, EmitError> {
    v.as_mapping_mut().ok_or(EmitError::NotMapping)
}

/// Append one item to a top-level sequence key (creating an empty sequence if the key is
/// absent). A structured operation, not string concatenation.
/// Returns the whole updated document string (body preserved byte for byte).
pub fn append_to_sequence(content: &str, key: &str, item: Value) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    let entry = map
        .entry(Value::String(key.to_string()))
        .or_insert(Value::Sequence(vec![]));
    match entry {
        Value::Sequence(seq) => seq.push(item),
        // Key exists but is not a sequence (e.g. null/placeholder) -> overwrite with a
        // one-element sequence.
        other => *other = Value::Sequence(vec![item]),
    }
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// Set/overwrite a top-level scalar key (e.g. `updated_at`). If the key is absent it is
/// inserted at the end.
pub fn set_scalar(content: &str, key: &str, value: Value) -> Result<String, EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    map.insert(Value::String(key.to_string()), value);
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// Set the value of the final key along `path` (key sequence from top level to deep); the
/// intermediate keys must already be Mappings.
/// Used to backfill nested values (e.g. `["classification","purpose"]`), via the Value round
/// trip, not concatenation.
/// A missing or non-Mapping intermediate key -> Err (no silent structure creation; leave it to
/// a human or to normalization to add first).
pub fn set_nested_scalar(content: &str, path: &[&str], value: Value) -> Result<String, EmitError> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| EmitError::NoKey("<empty path>".into()))?;
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let mut cur = as_mapping_mut(&mut v)?;
    for key in parents {
        let entry = cur
            .get_mut(Value::String((*key).to_string()))
            .ok_or_else(|| EmitError::NoKey((*key).to_string()))?;
        cur = entry.as_mapping_mut().ok_or(EmitError::NotMapping)?;
    }
    cur.insert(Value::String((*last).to_string()), value);
    let fm = emit_value(&v)?;
    Ok(join_document(&fm, &doc.body))
}

/// If a top-level key is missing, insert the given default at the end (idempotent: left
/// untouched if it already exists).
/// Used for one-off migrations that add a new key (such as `tags: []`). Returns
/// (updated content, whether inserted).
pub fn ensure_key(content: &str, key: &str, default: Value) -> Result<(String, bool), EmitError> {
    let doc = split_document(content)?;
    let mut v = parse_frontmatter(&doc.frontmatter)?;
    let map = as_mapping_mut(&mut v)?;
    let k = Value::String(key.to_string());
    if map.contains_key(&k) {
        // Already present: still output the whole document normalized (keeping the idempotent
        // baseline), but report not inserted.
        let fm = emit_value(&v)?;
        return Ok((join_document(&fm, &doc.body), false));
    }
    map.insert(k, default);
    let fm = emit_value(&v)?;
    Ok((join_document(&fm, &doc.body), true))
}

#[cfg(test)]
mod tests;
