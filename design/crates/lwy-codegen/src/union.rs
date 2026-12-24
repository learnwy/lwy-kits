//! Internally tagged unions: a `oneOf` whose alternatives are all objects that share one
//! required string key with a `const` value, which is how `schemars` describes a Rust enum with
//! `#[serde(tag = "…")]` and struct or unit variants. A newtype variant (an `allOf` merge), a
//! missing or inconsistent tag, or a repeated tag value is refused with the type's path.

use crate::model::{Case, Decl};
use crate::parse::{ParseError, doc, fail, object_fields};
use serde_json::{Map, Value};

/// The union `object` describes; `None` when it is not a `oneOf` of object schemas.
pub(crate) fn union(name: &str, object: &Map<String, Value>) -> Result<Option<Decl>, ParseError> {
    let Some(alternatives) = object.get("oneOf").and_then(Value::as_array) else {
        return Ok(None);
    };
    let is_object = |v: &Value| v.get("type").and_then(Value::as_str) == Some("object");
    if !alternatives.iter().any(is_object) {
        return Ok(None);
    }
    let alternatives = alternatives
        .iter()
        .map(|alternative| {
            alternative
                .as_object()
                .filter(|_| is_object(alternative))
                .ok_or_else(|| fail(name, "a union mixes object and non-object alternatives"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let tag = tag_key(name, &alternatives)?;
    let mut cases: Vec<Case> = Vec::with_capacity(alternatives.len());
    for alternative in alternatives {
        for unsupported in ["allOf", "anyOf", "oneOf", "$ref"] {
            if alternative.contains_key(unsupported) {
                return Err(fail(
                    name,
                    format!("a union alternative with `{unsupported}` (a newtype variant)"),
                ));
            }
        }
        let value = tag_value(alternative, &tag).unwrap_or_default().to_owned();
        if cases.iter().any(|c| c.tag == value) {
            return Err(fail(name, format!("the tag value `{value}` repeats")));
        }
        let path = format!("{name}.{value}");
        cases.push(Case {
            fields: object_fields(&path, alternative, Some(&tag))?,
            doc: doc(alternative),
            tag: value,
        });
    }
    Ok(Some(Decl::Union {
        name: name.to_owned(),
        doc: doc(object),
        tag,
        cases,
    }))
}

/// The `const` string of `key` in one alternative, when the key is required.
fn tag_value<'a>(alternative: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    let required = alternative.get("required").and_then(Value::as_array)?;
    if !required.iter().any(|r| r.as_str() == Some(key)) {
        return None;
    }
    alternative
        .get("properties")?
        .get(key)?
        .get("const")?
        .as_str()
}

/// The key every alternative requires with a `const` string: the first such key of the first
/// alternative's `required` list (serde writes the tag first).
fn tag_key(name: &str, alternatives: &[&Map<String, Value>]) -> Result<String, ParseError> {
    let first = alternatives
        .first()
        .ok_or_else(|| fail(name, "a union without alternatives"))?;
    first
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find(|key| alternatives.iter().all(|a| tag_value(a, key).is_some()))
        .map(str::to_owned)
        .ok_or_else(|| {
            fail(
                name,
                "a union without a shared `const` tag (only `#[serde(tag = \"…\")]` is supported)",
            )
        })
}

#[cfg(test)]
mod tests;
