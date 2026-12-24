use crate::model::{Decl, Ty};
use crate::parse::declarations;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Serialize;

/// A schedule.
#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[allow(dead_code)]
enum Schedule {
    /// Every day.
    Daily {
        hour: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        days: Vec<u32>,
    },
    OnceOnly {
        at: Option<String>,
    },
    Never,
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
#[allow(dead_code)]
enum Loose {
    A { a: u32 },
    B { b: String },
}

#[derive(Serialize, JsonSchema)]
#[allow(dead_code)]
struct Root {
    schedule: Schedule,
    loose: Loose,
}

fn definitions() -> serde_json::Map<String, serde_json::Value> {
    let mut generator = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator();
    generator.subschema_for::<Root>();
    generator.definitions().clone()
}

#[test]
fn an_internally_tagged_enum_is_a_union_of_its_variants() {
    let mut defs = definitions();
    defs.remove("Loose");
    defs.remove("Root");
    let decls = declarations(&defs).unwrap();
    let Decl::Union {
        name,
        doc,
        tag,
        cases,
    } = &decls[0]
    else {
        panic!("union: {decls:?}")
    };
    assert_eq!((name.as_str(), tag.as_str()), ("Schedule", "kind"));
    assert_eq!(doc.as_deref(), Some("A schedule."));
    let tags: Vec<_> = cases.iter().map(|c| c.tag.as_str()).collect();
    assert_eq!(tags, ["daily", "once-only", "never"]);
    assert_eq!(cases[0].doc.as_deref(), Some("Every day."));
    // The tag is not a field; required fields come first, then optional ones.
    let daily: Vec<_> = cases[0]
        .fields
        .iter()
        .map(|f| (f.wire.as_str(), f.required))
        .collect();
    assert_eq!(daily, [("hour", true), ("days", false)]);
    assert_eq!(
        cases[1].fields[0].ty,
        Ty::Nullable(Box::new(Ty::String)),
        "a required nullable stays nullable"
    );
    assert!(cases[2].fields.is_empty());
}

#[test]
fn an_untagged_union_is_refused_with_its_path() {
    let mut defs = definitions();
    defs.retain(|name, _| name == "Loose");
    assert_eq!(declarations(&defs).unwrap_err().path, "Loose");
    // A `oneOf` of objects with no shared tag is refused as well.
    let err = declarations(
        &serde_json::json!({ "Bare": { "oneOf": [
            { "type": "object", "properties": { "a": { "type": "string" } }, "required": ["a"] }
        ]}})
        .as_object()
        .cloned()
        .unwrap(),
    )
    .unwrap_err();
    assert_eq!(err.path, "Bare");
    assert!(err.reason.contains("tag"), "{}", err.reason);
}
