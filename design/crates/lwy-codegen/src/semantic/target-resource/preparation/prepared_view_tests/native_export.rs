use super::*;
use crate::semantic::symbol::RenderedTypes;
fn exported_callable() -> (TypeEmissionRequest, TargetResourceInputsV1) {
    let mut request = request();
    request.graph.nodes[0].shape = TypeShape::Scalar(ScalarKind::Unit);
    request.graph.nodes.push(TypeNode {
        id: TypeId(18),
        origin: OriginId(1),
        derives: vec![],
        shape: TypeShape::Callable(Callable {
            mode: CallMode::Sync,
            parameters: vec![],
            returns: TypeId(17),
            return_ownership: ReturnOwnership::Value,
            effects: vec![],
        }),
    });
    let function = symbol("run", DeclarationKind::Function);
    request.module_names.push(ModuleName {
        module: function.module.clone(),
        target: vec!["fixture".into()],
    });
    request.native_exports.push(RenderExport {
        function: function.clone(),
        callable: TypeId(18),
        type_arguments: vec![],
        const_arguments: vec![],
        name: "run".into(),
        abi: RenderAbiContract {
            id: "synthetic-native".into(),
            major: 1,
            minor: 0,
            calling_convention: CallingConvention::C,
            target_triple: "aarch64-apple-darwin".into(),
            pointer_bits: 64,
            byte_bits: 8,
            endianness: Endianness::Little,
            layout: AbiLayout::OpaqueV1,
            allocator_id: None,
            panic_exception_mode: PanicExceptionMode::NoForeignUnwind,
            thread_contract: revision("thread"),
        },
    });
    let inputs = TargetResourceInputsV1 {
        declarations: vec![DeclarationBindingV1 {
            symbol: function,
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable {
                signature: DeclSignature {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                    parameters: vec![],
                    returns: DeclType::Tuple(vec![]),
                    return_ownership: ReturnOwnership::Value,
                    call_mode: DeclCallMode::Sync,
                    effects: vec![],
                },
            },
        }],
        support_types: vec![],
    };
    (request, inputs)
}
#[test]
fn native_export_identity_marker_rejects_before_checked_pre_view_publication() {
    let (request, mut inputs) = exported_callable();
    let binding = binding();
    let structural = structural(&binding);
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    {
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &binding,
            resource_inputs: &inputs,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .expect("real graph Callable and its Unit signature form a valid positive control");
        assert!(matches!(
            view.declaration_with_work(&request.native_exports[0].function, &mut owner,)
                .unwrap()
                .body,
            DeclarationBodyV1::Callable { .. }
        ));
    }
    // Change only the body role; retain the exact Function symbol/Callable graph/ABI.
    inputs.declarations[0].body = DeclarationBodyV1::IdentityOnly;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let error = prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
        .err()
        .expect("an export marker must not become a checked emission input");
    assert!(matches!(
        error,
        SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::GraphInvalid,
            ..
        })
    ));
}
struct NoOtherArtifacts;
impl TargetArtifactBytesV1 for NoOtherArtifacts {
    fn get(&self, _: &str) -> Option<&[u8]> {
        None
    }
}
#[test]
fn final_reader_keeps_native_callable_body_rejection_as_an_independent_control() {
    let (request, inputs) = exported_callable();
    let binding = binding();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    // A finite metadata-only resource fixture; no executable native output is claimed.
    let types = TargetTypesV1 {
        rendered: RenderedTypes {
            files: vec![],
            symbols: vec![],
            alias_symbols: vec![],
            helper_requirements: vec![],
            origins: request.origins.clone(),
        },
        api: TargetTypeApiV1 {
            schema: "lwy.target-type-api".into(),
            major: 1,
            minor: 0,
            dialect: request.dialect.clone(),
            operations: vec![],
            frames: vec![],
            requirements: vec![],
        },
    };
    let closure = target_definition_closure_v1(&request, &types.api, &inputs, &control).unwrap();
    let projection = TargetResourceProjectionV1 {
        binding: binding.clone(),
        declarations: closure.declarations,
        definitions: closure.definitions,
        type_map: closure.type_map,
        layouts: vec![],
        operation_links: vec![],
        symbol_bindings: vec![],
        helper_imports: vec![],
        codec_projections: vec![],
        range_bindings: vec![],
        range_companion: None,
    };
    let artifact = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = TargetResourceAdmissionV1 {
        expected_binding: binding,
        resource: ArtifactRefV1 {
            path: artifact.path.clone(),
            kind: artifact.kind,
            media_type: artifact.media_type.clone(),
            bytes: artifact.bytes.len() as u64,
            content: artifact.content.clone(),
            origin_ids: artifact.origin_ids.clone(),
        },
        limits: request.limits.clone(),
    };
    assert!(read_target_type_resource_v1(&artifact.bytes, &admission, &NoOtherArtifacts).is_ok());
    // Keep canonical Wire encoding/integrity valid so rejection reaches the role law.
    let mut work = RenderWorkV1::new(control, request.limits.steps).unwrap();
    let mut decoded = super::super::super::assembly::admission::admit::decode(
        &artifact.bytes,
        request.limits.clone(),
        &mut work,
    )
    .unwrap();
    decoded.data.as_mut().unwrap().declarations[0].body = DeclarationBodyV1::IdentityOnly;
    let bad = super::super::super::wire::codec::wire_write::encode(
        decoded.data.as_ref().unwrap(),
        request.limits.artifact_bytes,
        &mut work,
    )
    .unwrap();
    admission.resource.bytes = bad.len() as u64;
    admission.resource.content = digest(&bad);
    assert!(matches!(
        read_target_type_resource_v1(&bad, &admission, &NoOtherArtifacts),
        Err(TargetResourceReadErrorV1::GraphInvalid)
    ));
}
