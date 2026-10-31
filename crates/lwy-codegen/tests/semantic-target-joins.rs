#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{graph::*, target_resource::*};
use support::*;

#[test]
fn dangling_duplicate_swapped_maps_and_wrong_symbols_use_their_exact_channels() {
    for case in 0..4 {
        let (mut request, types, mut projection) = fixture(None);
        let expected = match case {
            0 => {
                projection.operation_links[0].definition = DefinitionIdV1(99);
                TargetResourceReadErrorV1::MissingReference
            }
            1 => {
                projection
                    .definitions
                    .push(projection.definitions[0].clone());
                TargetResourceReadErrorV1::DuplicateKey
            }
            2 => {
                request.graph.nodes.push(TypeNode {
                    id: TypeId(18),
                    origin: OriginId(1),
                    shape: TypeShape::Scalar(ScalarKind::UInt8),
                    derives: vec![],
                });
                projection.definitions.push(DefinitionV1 {
                    id: DefinitionIdV1(1),
                    body: DefinitionBodyV1::RequestNode {
                        type_id: TypeId(18),
                    },
                });
                projection.type_map[0].definition = DefinitionIdV1(1);
                projection.type_map.push(TypeMapEntryV1 {
                    type_id: TypeId(18),
                    definition: DefinitionIdV1(0),
                });
                TargetResourceReadErrorV1::ProjectionMismatch
            }
            _ => {
                projection.symbol_bindings[1].target.name = "other".into();
                TargetResourceReadErrorV1::SymbolMismatch
            }
        };
        assert!(
            matches!(target_type_resource_v1(&request,&types,&projection),Err(error)if error==expected)
        );
    }
}

#[test]
fn missing_or_modified_supplied_artifact_is_integrity_failure() {
    let (request, types, projection) = fixture(None);
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits);
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(vec![])),
        Err(TargetResourceReadErrorV1::Integrity)
    ));
    let mut bundle = Bundle(types.rendered.files);
    bundle.0[0].bytes.push(b' ');
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &bundle),
        Err(TargetResourceReadErrorV1::Integrity)
    ));
}

#[test]
fn trusted_admission_limits_and_changed_original_inputs_fail_closed() {
    let (request, types, projection) = fixture(None);
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(&resource, projection.binding, request.limits);
    let bundle = Bundle(types.rendered.files);
    admission.limits.artifact_bytes = resource.bytes.len() as u64 - 1;
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &bundle),
        Err(TargetResourceReadErrorV1::Limit)
    ));
    admission.limits.artifact_bytes = 1_000_000;
    admission.expected_binding.compiler = revision("different-compiler");
    assert!(matches!(
        read_target_type_resource_v1(&resource.bytes, &admission, &bundle),
        Err(TargetResourceReadErrorV1::RequestMismatch)
    ));
}

#[test]
fn helper_signature_revision_owner_content_and_missing_import_are_helper_mismatch() {
    for case in 0..4 {
        let (request, types, mut projection, _, _) = range_fixture();
        match case {
            0 => projection.helper_imports[0].declaration.return_ownership = ReturnOwnership::Owned,
            1 => projection.helper_imports[0].key.revision.patch += 1,
            2 => projection.helper_imports[0].package.source = digest(b"wrong package content"),
            _ => {
                projection.helper_imports.remove(0);
            }
        }
        assert!(matches!(
            target_type_resource_v1(&request, &types, &projection),
            Err(TargetResourceReadErrorV1::HelperMismatch)
        ));
    }
}
