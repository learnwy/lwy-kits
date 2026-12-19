//! JSON Schema (draft 2020-12, as `schemars` emits it for serialization) → [`Decl`]s.
//!
//! The accepted subset is what a wire contract needs and both target languages express
//! directly: objects with fixed keys, string enums, strings, booleans, integers, numbers,
//! arrays, string-keyed maps, nullable values, references, "any JSON", and internally tagged
//! unions (read by the `union` module). An untagged or externally tagged union, `flatten` that
//! schemars cannot merge, a tuple, or a numeric enum is refused with the offending path, so a
//! contract that would render wrongly fails at generation time instead.

use crate::model::{Decl, Field, Ty, Variant};
use serde_json::{Map, Value};
use thiserror::Error;

/// A schema outside the supported subset.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{path}: {reason}")]
pub struct ParseError {
    /// Where in the definitions the shape was found (`ErrorBody.code`).
    pub path: String,
    /// What is not supported.
    pub reason: String,
}

pub(crate) fn fail(path: &str, reason: impl Into<String>) -> ParseError {
    ParseError {
        path: path.to_owned(),
        reason: reason.into(),
    }
}

/// Every definition of `defs`, by name, as a declaration.
pub fn declarations(defs: &Map<String, Value>) -> Result<Vec<Decl>, ParseError> {
    defs.iter()
        .map(|(name, schema)| decl(name, schema))
        .collect()
}

pub(crate) fn doc(schema: &Map<String, Value>) -> Option<String> {
    schema
        .get("description")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn decl(name: &str, schema: &Value) -> Result<Decl, ParseError> {
    let object = schema
        .as_object()
        .ok_or_else(|| fail(name, "a definition must be an object schema"))?;
    if let Some(union) = crate::union::union(name, object)? {
        return Ok(union);
    }
    if let Some(variants) = enum_variants(name, object)? {
        return Ok(Decl::Enum {
            name: name.to_owned(),
            doc: doc(object),
            variants,
        });
    }
    if object.get("type").and_then(Value::as_str) != Some("object") {
        return Err(fail(
            name,
            "only objects and string enums can be named types",
        ));
    }
    if object.contains_key("additionalProperties")
        && object.get("additionalProperties") != Some(&Value::Bool(false))
    {
        return Err(fail(name, "a struct cannot also be a map"));
    }
    for unsupported in ["allOf", "anyOf", "oneOf", "patternProperties", "if"] {
        if object.contains_key(unsupported) {
            return Err(fail(name, format!("`{unsupported}` (flatten or a union)")));
        }
    }
    Ok(Decl::Struct {
        name: name.to_owned(),
        doc: doc(object),
        fields: object_fields(name, object, None)?,
    })
}

/// The fields of an object schema, without the key `skip` (a union's tag): required fields in
/// declaration order, then optional fields by wire name.
pub(crate) fn object_fields(
    name: &str,
    object: &Map<String, Value>,
    skip: Option<&str>,
) -> Result<Vec<Field>, ParseError> {
    let empty = Map::new();
    let properties = object
        .get("properties")
        .map(|p| {
            p.as_object()
                .ok_or_else(|| fail(name, "`properties` must be an object"))
        })
        .transpose()?
        .unwrap_or(&empty);
    let required: Vec<&str> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut fields = Vec::with_capacity(properties.len());
    // `required` keeps declaration order; the property map does not, so optional fields follow
    // in wire-name order.
    for key in required.iter().filter(|key| Some(**key) != skip) {
        let schema = properties
            .get(*key)
            .ok_or_else(|| fail(name, format!("required `{key}` has no property")))?;
        fields.push(field(name, key, schema, true)?);
    }
    for (key, schema) in properties {
        if !required.contains(&key.as_str()) && Some(key.as_str()) != skip {
            fields.push(field(name, key, schema, false)?);
        }
    }
    Ok(fields)
}

fn field(owner: &str, key: &str, schema: &Value, required: bool) -> Result<Field, ParseError> {
    let path = format!("{owner}.{key}");
    let ty = ty(&path, schema)?;
    // An omitted key is already "absent"; its `null` alternative adds nothing on the wire a
    // serializer that skips `None` produces.
    let ty = match ty {
        Ty::Nullable(inner) if !required => *inner,
        other => other,
    };
    Ok(Field {
        wire: key.to_owned(),
        doc: schema
            .as_object()
            .and_then(|o| o.get("description"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        ty,
        required,
    })
}

/// The values of a string enum definition: `{"type":"string","enum":[…]}`, or a `oneOf` of
/// `const`/`enum` string schemas (how `schemars` keeps documented variants); `None` when the
/// schema is not an enum.
fn enum_variants(
    name: &str,
    object: &Map<String, Value>,
) -> Result<Option<Vec<Variant>>, ParseError> {
    if let Some(values) = object.get("enum") {
        return strings(name, values, None).map(Some);
    }
    let Some(alternatives) = object.get("oneOf").and_then(Value::as_array) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for alternative in alternatives {
        let alternative = alternative
            .as_object()
            .ok_or_else(|| fail(name, "a `oneOf` alternative must be an object"))?;
        let doc = doc(alternative);
        if let Some(value) = alternative.get("const") {
            let wire = value
                .as_str()
                .ok_or_else(|| fail(name, "only string enums are supported"))?;
            out.push(Variant {
                wire: wire.to_owned(),
                doc,
            });
        } else if let Some(values) = alternative.get("enum") {
            out.extend(strings(name, values, doc)?);
        } else {
            return Err(fail(
                name,
                "a tagged or data-carrying enum is not supported",
            ));
        }
    }
    Ok(Some(out))
}

fn strings(name: &str, values: &Value, doc: Option<String>) -> Result<Vec<Variant>, ParseError> {
    values
        .as_array()
        .ok_or_else(|| fail(name, "`enum` must be an array"))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(|wire| Variant {
                    wire: wire.to_owned(),
                    doc: doc.clone(),
                })
                .ok_or_else(|| fail(name, "only string enums are supported"))
        })
        .collect()
}

/// The type of one property or element schema.
pub fn ty(path: &str, schema: &Value) -> Result<Ty, ParseError> {
    let object = match schema {
        Value::Bool(true) => return Ok(Ty::Json),
        Value::Object(object) => object,
        _ => return Err(fail(path, "unsupported schema")),
    };
    if let Some(reference) = object.get("$ref").and_then(Value::as_str) {
        let name = reference
            .strip_prefix("#/$defs/")
            .ok_or_else(|| fail(path, format!("unsupported reference `{reference}`")))?;
        return Ok(Ty::Named(name.to_owned()));
    }
    if let Some(alternatives) = object.get("anyOf").and_then(Value::as_array) {
        let is_null = |v: &Value| v.get("type").and_then(Value::as_str) == Some("null");
        return match alternatives.as_slice() {
            [a, b] if is_null(b) => Ok(Ty::Nullable(Box::new(ty(path, a)?))),
            [a, b] if is_null(a) => Ok(Ty::Nullable(Box::new(ty(path, b)?))),
            _ => Err(fail(path, "a union other than `T | null` is not supported")),
        };
    }
    for unsupported in ["oneOf", "allOf", "const", "enum", "prefixItems"] {
        if object.contains_key(unsupported) {
            return Err(fail(
                path,
                format!("inline `{unsupported}`; name the type instead"),
            ));
        }
    }
    match object.get("type") {
        None => Ok(Ty::Json),
        Some(Value::String(kind)) => scalar(path, kind, object),
        Some(Value::Array(kinds)) => {
            let kinds: Vec<&str> = kinds.iter().filter_map(Value::as_str).collect();
            match kinds.as_slice() {
                [kind, "null"] | ["null", kind] => {
                    Ok(Ty::Nullable(Box::new(scalar(path, kind, object)?)))
                }
                _ => Err(fail(path, "a multi-type schema other than `T | null`")),
            }
        }
        Some(_) => Err(fail(path, "`type` must be a string or an array")),
    }
}

fn scalar(path: &str, kind: &str, object: &Map<String, Value>) -> Result<Ty, ParseError> {
    match kind {
        "string" => Ok(Ty::String),
        "boolean" => Ok(Ty::Bool),
        "number" => Ok(Ty::Float),
        "integer" => Ok(match object.get("format").and_then(Value::as_str) {
            Some("int64") => Ty::Int64,
            Some("uint64") => Ty::UInt64,
            _ => Ty::Int,
        }),
        "array" => {
            let items = object
                .get("items")
                .ok_or_else(|| fail(path, "an array without `items`"))?;
            Ok(Ty::Array(Box::new(ty(&format!("{path}[]"), items)?)))
        }
        "object" => {
            if object.contains_key("properties") {
                return Err(fail(path, "an inline object; name the type instead"));
            }
            match object.get("additionalProperties") {
                Some(values) => Ok(Ty::Map(Box::new(ty(&format!("{path}{{}}"), values)?))),
                None => Ok(Ty::Map(Box::new(Ty::Json))),
            }
        }
        other => Err(fail(path, format!("unsupported type `{other}`"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn defs(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }

    #[test]
    fn a_struct_keeps_required_order_then_sorts_optional_fields() {
        let decls = declarations(&defs(json!({
            "Body": {
                "type": "object",
                "description": "A body.",
                "properties": {
                    "zeta": { "type": "string" },
                    "alpha": { "type": ["string", "null"] },
                    "code": { "$ref": "#/$defs/Code" },
                    "beta": { "type": "integer", "format": "uint64" }
                },
                "required": ["zeta", "code"]
            }
        })))
        .unwrap();
        let Decl::Struct { fields, doc, .. } = &decls[0] else {
            panic!("struct")
        };
        assert_eq!(doc.as_deref(), Some("A body."));
        let names: Vec<_> = fields.iter().map(|f| f.wire.as_str()).collect();
        assert_eq!(names, ["zeta", "code", "alpha", "beta"]);
        assert_eq!(fields[1].ty, Ty::Named("Code".into()));
        // An optional nullable collapses to the plain type: absent already means none.
        assert_eq!(fields[2].ty, Ty::String);
        assert_eq!(fields[3].ty, Ty::UInt64);
    }

    #[test]
    fn enums_read_both_plain_and_documented_forms() {
        let decls = declarations(&defs(json!({
            "Plain": { "type": "string", "enum": ["a", "b"] },
            "Documented": { "oneOf": [
                { "type": "string", "enum": ["x"] },
                { "type": "string", "const": "y", "description": "Why." }
            ]}
        })))
        .unwrap();
        let Decl::Enum { variants, .. } = &decls[0] else {
            panic!("enum")
        };
        assert_eq!(variants[1].wire, "y");
        assert_eq!(variants[1].doc.as_deref(), Some("Why."));
    }

    #[test]
    fn unsupported_shapes_name_their_path() {
        let err = declarations(&defs(json!({
            "Tagged": { "oneOf": [{ "type": "object", "properties": {} }] }
        })))
        .unwrap_err();
        assert_eq!(err.path, "Tagged");
        let err = ty("T.f", &json!({ "type": ["string", "integer"] })).unwrap_err();
        assert_eq!(err.path, "T.f");
        assert_eq!(
            ty(
                "T.m",
                &json!({ "type": "object", "additionalProperties": { "type": "string" } })
            ),
            Ok(Ty::Map(Box::new(Ty::String)))
        );
        assert_eq!(
            ty(
                "T.n",
                &json!({ "anyOf": [{ "$ref": "#/$defs/X" }, { "type": "null" }] })
            ),
            Ok(Ty::Nullable(Box::new(Ty::Named("X".into()))))
        );
        assert_eq!(ty("T.j", &json!(true)), Ok(Ty::Json));
    }
}
