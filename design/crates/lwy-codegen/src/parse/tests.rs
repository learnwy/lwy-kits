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
