use super::*;

const RAW: &str = r#"---
id: item:fixture
type: item
name: Fixture ñame
aliases: []
state: current
created_at: "2026-07-22T19:04:43+08:00"
updated_at: "2026-08-04T11:41:53+08:00"
label: fixture-label
identities:
  - system: fixture-system
    id_type: fixture-id
    id: "fx_000"
bindings:
  - role: contributor
    scope: fixture:sample-project
    valid_from: "2026-02-25"
    valid_to: null
    state: explicit
    validity: current
    sources:
      - "fixture-ref:001"
links:
  - kind: fixture-kind
    scope: fixture:sample-project
    state: explicit
    validity: current
    sources:
      - "fixture-ref:002"
sources: []
---
# Fixture ñame

## Notes

Hand-written body, preserved byte for byte: ñ, ü, 正文.
"#;

#[test]
fn normalize_lossless_and_idempotent() {
    let once = normalize_document(RAW).unwrap();
    let twice = normalize_document(&once).unwrap();
    assert_eq!(once, twice, "normalize must be idempotent");
    // Nested fields are not lost (typed flatten emit would drop system/kind).
    assert!(
        once.contains("system: fixture-system"),
        "identities.system preserved"
    );
    assert!(once.contains("kind: fixture-kind"), "links.kind preserved");
    // Body preserved byte for byte.
    assert!(once.contains("## Notes\n\nHand-written body, preserved byte for byte: ñ, ü, 正文.\n"));
}

#[test]
fn normalize_preserves_all_yaml_semantics() {
    // Parse the original and normalized frontmatter; the Values must be deeply equal (zero
    // semantic loss).
    let once = normalize_document(RAW).unwrap();
    let raw_fm = split_document(RAW).unwrap().frontmatter;
    let out_fm = split_document(&once).unwrap().frontmatter;
    let v1: Value = parse_frontmatter(&raw_fm).unwrap();
    let v2: Value = parse_frontmatter(&out_fm).unwrap();
    assert_eq!(v1, v2, "no semantic loss across normalize");
}

#[test]
fn append_source_adds_exactly_one() {
    // Normalize to the baseline first, then append one source.
    let base = normalize_document(RAW).unwrap();
    let mut item = Mapping::new();
    item.insert(
        Value::String("kind".into()),
        Value::String("fixture-ref".into()),
    );
    item.insert(
        Value::String("ref".into()),
        Value::String("fixture-ref:new".into()),
    );
    let out = append_to_sequence(&base, "sources", Value::Mapping(item)).unwrap();
    // Semantically, sources gained one entry.
    let v: Value = parse_frontmatter(&split_document(&out).unwrap().frontmatter).unwrap();
    let sources = v.get("sources").unwrap().as_sequence().unwrap();
    assert_eq!(sources.len(), 1);
    assert_eq!(
        sources[0].get("ref").unwrap().as_str(),
        Some("fixture-ref:new")
    );
    // Body untouched.
    assert!(out.contains("Hand-written body, preserved byte for byte: ñ, ü, 正文."));
    // Normalizing again changes nothing (the append output is already canonical).
    assert_eq!(normalize_document(&out).unwrap(), out);
}

#[test]
fn ensure_key_inserts_once_then_idempotent() {
    let base = normalize_document(RAW).unwrap();
    // tags absent -> inserted.
    let (out, inserted) = ensure_key(&base, "tags", Value::Sequence(vec![])).unwrap();
    assert!(inserted);
    assert!(out.contains("tags: []"));
    // Ensure again -> not inserted twice.
    let (out2, inserted2) = ensure_key(&out, "tags", Value::Sequence(vec![])).unwrap();
    assert!(!inserted2);
    assert_eq!(out2, out);
}

#[test]
fn set_scalar_updates_updated_at() {
    let base = normalize_document(RAW).unwrap();
    let out = set_scalar(
        &base,
        "updated_at",
        Value::String("2026-09-01T00:00:00+08:00".into()),
    )
    .unwrap();
    assert!(out.contains("updated_at: 2026-09-01T00:00:00+08:00"));
    // Only one place changes; created_at is untouched.
    assert!(out.contains("created_at: 2026-07-22T19:04:43+08:00"));
}

#[test]
fn set_nested_scalar_sets_a_nested_placeholder() {
    // A snippet with a classification.purpose placeholder; backfill the real value.
    let doc = "---\nid: item:g\ntype: item\nname: G\nclassification:\n  domain:\n    value: sample\n  purpose: null\n---\n# G\n";
    let out = set_nested_scalar(
        doc,
        &["classification", "purpose"],
        Value::String("技术".into()),
    )
    .unwrap();
    assert!(out.contains("purpose: 技术"));
    // domain untouched.
    assert!(out.contains("value: sample"));
}

#[test]
fn set_nested_scalar_missing_parent_errors() {
    let doc = "---\nid: item:g\ntype: item\n---\nbody\n";
    let err = set_nested_scalar(doc, &["classification", "purpose"], Value::Null).unwrap_err();
    assert!(matches!(err, EmitError::NoKey(_)));
}
