mod support;
use lwy_codegen::semantic::{graph::*, request::*, validate::*};
use support::*;
#[test]
fn dangling_and_duplicate_ids_and_inconsistent_arities_are_typed_failures() {
    let mut r = tree();
    r.graph.roots.push(TypeId(999));
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::DanglingType
    );
    r.graph.roots.pop();
    r.graph.nodes.push(r.graph.nodes[0].clone());
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::DuplicateType
    );
    r.graph.nodes.pop();
    let mut copy = r.graph.nodes[1].clone();
    copy.id = TypeId(20);
    if let TypeShape::Union { identity, .. } = &mut copy.shape {
        identity.type_arguments.clear();
    }
    r.graph.nodes.push(copy);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Specialization
    );
}
#[test]
fn field_tag_and_alias_collisions_cannot_enter_a_validated_request() {
    let mut r = tree();
    if let TypeShape::Union { cases, .. } = &mut r.graph.nodes[1].shape {
        cases[1].tag = "leaf".into();
    }
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Name
    );
    let mut r = tree();
    if let TypeShape::Union { cases, .. } = &mut r.graph.nodes[1].shape {
        cases[0].fields[0].wire_name = "kind".into();
    }
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Name
    );
    let mut r = tree();
    r.graph.aliases.push(r.graph.aliases[0].clone());
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Name
    );
}
#[test]
fn schema_revision_digest_and_limits_reject_before_planning() {
    let mut r = tree();
    r.graph.major = 2;
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Schema
    );
    r.graph.major = 1;
    r.graph.semantics.content = Digest("A".repeat(64));
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Identity
    );
    r.graph.semantics = revision();
    r.limits.type_nodes = 1;
    assert_eq!(
        validate_request(&r).unwrap_err().code,
        RenderRejectCode::Limit
    );
    r.limits.type_nodes = 100;
    r.limits.steps = 1;
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Steps
    );
}
#[test]
fn origin_cycles_dangling_ids_and_inconsistent_source_revisions_reject() {
    let mut r = tree();
    r.origins.entries[0].parents = vec![OriginId(0)];
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Origin
    );
    r.origins.entries[0].parents = vec![OriginId(30)];
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Origin
    );
    r.origins.entries[0].parents.clear();
    r.graph.nodes[0].origin = OriginId(5);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Origin
    );
    r.graph.nodes[0].origin = OriginId(0);
    let source = SourceOrigin {
        file: FileId {
            package: module().package,
            path: "model.lwy".into(),
        },
        revision: SourceRevision {
            content: digest('d'),
            host_sequence: 1,
            editor_version: Some(2),
        },
        range: ByteRange { start: 0, end: 2 },
    };
    r.origins.entries[0].source = Some(source.clone());
    let mut other = r.origins.entries[0].clone();
    other.id = OriginId(1);
    other.source.as_mut().unwrap().revision.content = digest('e');
    r.origins.entries.push(other);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Origin
    );
}
#[test]
fn nullable_json_and_nested_nullable_do_not_hide_ambiguous_null() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Json)),
            node(2, TypeShape::Nullable(TypeId(1))),
        ],
        2,
    );
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Presence
    );
    r.graph.nodes[0].shape = TypeShape::Nullable(TypeId(2));
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Presence
    );
}
#[test]
fn native_exports_need_a_real_callable_and_stable_explicit_abi() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Unit)),
            node(2, TypeShape::Callable(callable())),
        ],
        1,
    );
    let export = RenderExport {
        function: symbol("run", DeclarationKind::Function),
        callable: TypeId(2),
        type_arguments: vec![],
        const_arguments: vec![],
        name: "run".into(),
        abi: abi(),
    };
    r.native_exports.push(export);
    validate_request(&r).unwrap();
    r.native_exports[0].callable = TypeId(1);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Export
    );
    r.native_exports[0].callable = TypeId(2);
    r.native_exports[0].abi.layout = AbiLayout::ExactBuildInternal;
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Export
    );
    r.native_exports[0].abi = abi();
    r.native_exports[0].abi.byte_bits = 16;
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Export
    );
}
