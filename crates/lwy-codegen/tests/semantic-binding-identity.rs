#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};
use std::cell::Cell;
fn hex(bytes: &str) -> Vec<u8> {
    bytes
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn monomorphic_symbols_reversibly_carry_the_entire_normalized_key() {
    let (request, _, _) = baseline::fixture(None);
    let key = key();
    let package = target_package();
    let module = vec!["operations".into()];
    let location = BindingSymbolLocationV1 {
        package: &package.package,
        module: &module,
        kind: TargetSymbolKindV1::Function,
        token_limit: 100_000,
        qualified_limit: 200_000,
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let encoded = encode_concrete_binding_key_with_work_v1(&request, &key, &mut work).unwrap();
    let names = allocate_target_binding_symbols_with_work_v1(
        &request,
        "I/i32/add",
        &key,
        TargetConventionV1::Leaf,
        &location,
        &package,
        &[],
        &[OriginId(1)],
        &mut work,
    )
    .unwrap();
    let (leaf, key_hex) = names
        .primary
        .name
        .strip_prefix("lwy_v1_")
        .unwrap()
        .split_once("_i")
        .unwrap();
    assert_eq!(hex(leaf), b"I/i32/add");
    assert_eq!(hex(key_hex), encoded);
    let decoded: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded["signature"]["parameters"][0]["name"], "p0");
    assert_eq!(decoded["signature"]["parameters"][1]["name"], "p1");
    assert_eq!(names.roles[0].0, BindingRoleKindV1::Call);
    assert_eq!(names.roles[0].1, names.primary);
}
#[test]
fn keys_ignore_graph_ids_names_and_effect_discovery_but_preserve_semantics() {
    let (request, _, _) = baseline::fixture(None);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut first = key();
    let a = OperationRef {
        interface_id: "service".into(),
        version: 2,
        operation: "read".into(),
    };
    let b = OperationRef {
        interface_id: "service".into(),
        version: 10,
        operation: "read".into(),
    };
    first.signature.effects = vec![b.clone(), a.clone(), a.clone()];
    let expected = encode_concrete_binding_key_with_work_v1(&request, &first, &mut work).unwrap();
    let mut reordered = first.clone();
    reordered.signature.parameters[0].name = "renamed".into();
    reordered.signature.effects = vec![a, b];
    assert_eq!(
        expected,
        encode_concrete_binding_key_with_work_v1(&request, &reordered, &mut work).unwrap()
    );
    let decoded: serde_json::Value = serde_json::from_slice(&expected).unwrap();
    assert_eq!(decoded["signature"]["effects"][0]["version"], "2");
    assert_eq!(decoded["signature"]["effects"][1]["version"], "10");
    reordered.arguments.push(DeclArgument::Length(3));
    assert_ne!(
        expected,
        encode_concrete_binding_key_with_work_v1(&request, &reordered, &mut work).unwrap()
    );
    let mut other_request = request.clone();
    other_request.graph.nodes[0].id = TypeId(400);
    other_request.graph.roots[0] = TypeId(400);
    other_request.origins.entries[0].id = OriginId(900);
    let mut other = SourceTargetWorkV1::new(&other_request, &control, None).unwrap();
    assert_eq!(
        expected,
        encode_concrete_binding_key_with_work_v1(&other_request, &first, &mut other).unwrap()
    );
}
#[test]
fn unresolved_parameters_and_cross_path_finite_tags_reject() {
    let (request, _, _) = baseline::fixture(None);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut key = key();
    key.signature.returns = DeclType::Parameter(0);
    assert!(matches!(
        encode_concrete_binding_key_with_work_v1(&request, &key, &mut work),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    key.signature.returns = ty("Int32");
    key.finite_call = FiniteCallV1::TupleConstruct;
    assert!(encode_concrete_binding_key_with_work_v1(&request, &key, &mut work).is_err());
}
#[test]
fn full_role_names_obey_exact_limits_and_case_folded_collisions() {
    let (request, _, _) = baseline::fixture(None);
    let key = key();
    let mut package = target_package();
    let module = vec!["operations".into()];
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut location = BindingSymbolLocationV1 {
        package: &package.package,
        module: &module,
        kind: TargetSymbolKindV1::Function,
        token_limit: 100_000,
        qualified_limit: 200_000,
    };
    let names = allocate_target_binding_symbols_with_work_v1(
        &request,
        "I/i32/add",
        &key,
        TargetConventionV1::CallbackFrame,
        &location,
        &package,
        &[],
        &[],
        &mut work,
    )
    .unwrap();
    assert_eq!(
        names
            .roles
            .iter()
            .map(|(role, _)| *role)
            .collect::<Vec<_>>(),
        vec![
            BindingRoleKindV1::Begin,
            BindingRoleKindV1::Resume,
            BindingRoleKindV1::Cancel,
            BindingRoleKindV1::Ack
        ]
    );
    let exact = names.roles.iter().map(|(_, s)| s.name.len()).max().unwrap() as u32;
    location.token_limit = exact;
    assert!(
        allocate_target_binding_symbols_with_work_v1(
            &request,
            "I/i32/add",
            &key,
            TargetConventionV1::CallbackFrame,
            &location,
            &package,
            &[],
            &[],
            &mut work
        )
        .is_ok()
    );
    location.token_limit = exact - 1;
    assert!(matches!(
        allocate_target_binding_symbols_with_work_v1(
            &request,
            "I/i32/add",
            &key,
            TargetConventionV1::CallbackFrame,
            &location,
            &package,
            &[],
            &[],
            &mut work
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
    location.token_limit = exact;
    let occupied = vec![BindingOccupiedNameV1 {
        package: package.package.clone(),
        module: vec!["OPERATIONS".into()],
        name: names.primary.name.to_ascii_uppercase(),
        origin: OriginId(9),
    }];
    assert!(matches!(
        allocate_target_binding_symbols_with_work_v1(
            &request,
            "I/i32/add",
            &key,
            TargetConventionV1::CallbackFrame,
            &location,
            &package,
            &occupied,
            &[OriginId(1)],
            &mut work
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::NameCollision,
            ..
        }))
    ));
    package.symbol_limit = exact - 1;
    let location = BindingSymbolLocationV1 {
        package: &package.package,
        module: &module,
        kind: TargetSymbolKindV1::Function,
        token_limit: exact,
        qualified_limit: 200_000,
    };
    assert!(
        allocate_target_binding_symbols_with_work_v1(
            &request,
            "I/i32/add",
            &key,
            TargetConventionV1::CallbackFrame,
            &location,
            &package,
            &[],
            &[],
            &mut work
        )
        .is_err()
    );
}
#[test]
fn remaining_work_and_first_terminal_state_cannot_be_reset() {
    let (mut request, _, _) = baseline::fixture(None);
    let key = key();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let cost = {
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        encode_concrete_binding_key_with_work_v1(&request, &key, &mut work).unwrap();
        work.performed()
    };
    request.limits.steps = cost;
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    encode_concrete_binding_key_with_work_v1(&request, &key, &mut work).unwrap();
    assert!(encode_concrete_binding_key_with_work_v1(&request, &key, &mut work).is_err());
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        encode_concrete_binding_key_with_work_v1(&request, &key, &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        encode_concrete_binding_key_with_work_v1(&request, &key, &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
