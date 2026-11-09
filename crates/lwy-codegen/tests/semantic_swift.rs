#![cfg(feature = "semantic-swift")]
#[path = "target-resource-support/mod.rs"]
mod support;
#[path = "swift_support/fixture.rs"]
mod fixture;
#[path = "swift_support/nominal.rs"]
mod nominal;
#[path = "swift_support/changed.rs"]
mod changed;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render::swift::*, render_control::*, request::*, symbol::*, target_resource::*,
    target_types::*,
};

#[test]
fn returned_symbols_bind_actual_utf8_artifacts_and_owned_clone_signatures() {
    let (request, options, validation) = inputs();
    let output = render_swift_v1(&request, &options, &validation).expect("funded Swift graph");
    for symbol in &output.rendered.symbols {
        let file = output
            .rendered
            .files
            .iter()
            .find(|file| file.path == symbol.target.artifact)
            .expect("actual artifact");
        let source = std::str::from_utf8(&file.bytes).expect("Swift UTF-8");
        assert!(source.contains(&symbol.target.name));
        assert_eq!(support::digest(&file.bytes), file.content);
    }
    let cloned = output
        .api
        .operations
        .iter()
        .find(|operation| {
            operation.type_id == TypeId(81) && operation.role == ValueOperationRoleV1::Clone
        })
        .unwrap();
    assert_eq!(cloned.return_ownership, ReturnOwnership::Owned);
    assert_eq!(cloned.signature.returns, TargetTypeRefV1::Graph(TypeId(81)));
    let equality = output
        .api
        .operations
        .iter()
        .find(|operation| {
            operation.type_id == TypeId(81) && operation.role == ValueOperationRoleV1::Equal
        })
        .unwrap();
    assert_eq!(
        equality.signature.returns,
        TargetTypeRefV1::Graph(TypeId(17))
    );
    assert!(
        output
            .rendered
            .files
            .iter()
            .any(|file| file.path == "Package.swift")
    );
    // A selected generated profile is never implied by ordinary host output.
    assert!(output.api.frames.is_empty());
}

#[test]
fn source_resource_is_readable_after_original_request_and_preparation_are_gone() {
    let (binding, limits, output) = {
        let (request, options, validation) = inputs();
        let binding = support::binding();
        let metadata = TargetResourceInputsV1 {
            declarations: vec![],
            support_types: vec![],
        };
        let probe = Probe(RenderControlStateV1::Continue);
        let options = SourceTargetRenderOptionsV1 {
            structural: &options,
            binding: &binding,
            resource_inputs: &metadata,
            internal_hasher: None,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            },
        };
        let owned = render_swift_source_types_v1(&request, &options, &validation)
            .expect("source controlled H output");
        (
            binding.clone(),
            request.limits.clone(),
            owned.read(&options.control).unwrap().clone(),
        )
    };
    let artifact = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == "lwy.target-type-resource.v1.json")
        .expect("complete resource");
    let admission = TargetResourceAdmissionV1 {
        expected_binding: binding.clone(),
        resource: ArtifactRefV1 {
            path: artifact.path.clone(),
            kind: artifact.kind,
            media_type: artifact.media_type.clone(),
            bytes: artifact.bytes.len() as u64,
            content: artifact.content.clone(),
            origin_ids: artifact.origin_ids.clone(),
        },
        limits,
    };
    let bundle = Bundle(&output.rendered.files);
    let resolved = read_target_type_resource_v1(&artifact.bytes, &admission, &bundle)
        .expect("fresh independent reader");
    let operation = resolved
        .operation(
            &binding,
            TypeId(81),
            ValueOperationRoleV1::Clone,
            None,
            None,
        )
        .unwrap();
    let span = resolved
        .symbol(&operation.target)
        .expect("actual indexed declaration");
    let file = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == span.target.artifact)
        .unwrap();
    let declaration = &file.bytes[span.declaration_start as usize..span.declaration_end as usize];
    let declaration = std::str::from_utf8(declaration).unwrap();
    assert!(declaration.starts_with("public func "));
    assert!(declaration.contains(&operation.target.name));
    let mut changed = admission;
    changed.expected_binding.request.generation += 1;
    assert!(matches!(
        read_target_type_resource_v1(&artifact.bytes, &changed, &bundle),
        Err(TargetResourceReadErrorV1::RequestMismatch)
    ));
    export_if_selected(&output);
}

#[test]
fn control_termination_precedes_unavailable_selected_ports() {
    for state in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let (request, options, validation) = inputs();
        let binding = support::binding();
        let metadata = TargetResourceInputsV1 {
            declarations: vec![],
            support_types: vec![],
        };
        let probe = Probe(state);
        let source = SourceTargetRenderOptionsV1 {
            structural: &options,
            binding: &binding,
            resource_inputs: &metadata,
            internal_hasher: None,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
        };
        let result = render_swift_source_types_v1(&request, &source, &validation);
        assert!(matches!(
            (state, result),
            (
                RenderControlStateV1::Cancelled,
                Err(SourceTypeRenderErrorV1::Cancelled)
            ) | (
                RenderControlStateV1::Invalidated,
                Err(SourceTypeRenderErrorV1::Invalidated)
            )
        ));
    }
}

#[test]
fn wrong_target_and_unfunded_output_do_not_publish_artifacts() {
    let (mut request, options, validation) = inputs();
    render_swift_v1(&request, &options, &validation).expect("funded control");
    request.dialect = Dialect::TypeScript;
    assert!(render_swift_v1(&request, &options, &validation).is_err());
    request.dialect = Dialect::Swift;
    request.limits.artifact_bytes = 1;
    assert!(render_swift_v1(&request, &options, &validation).is_err());
}

struct Probe(RenderControlStateV1);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0
    }
}
struct Bundle<'a>(&'a [ArtifactFile]);
impl TargetArtifactBytesV1 for Bundle<'_> {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}

#[test]
fn admitted_plain_range_route_preserves_the_ordinary_images_for_all_integer_families() {
    use lwy_codegen::semantic::range_protocol::*;
    let (request, options, validation) = inputs();
    let range = support::symbol("Range", DeclarationKind::BuiltinType);
    let integers = [
        (ScalarKind::Int8, "Int8"),
        (ScalarKind::Int16, "Int16"),
        (ScalarKind::Int32, "Int32"),
        (ScalarKind::Int64, "Int64"),
        (ScalarKind::UInt8, "UInt8"),
        (ScalarKind::UInt16, "UInt16"),
        (ScalarKind::UInt32, "UInt32"),
        (ScalarKind::UInt64, "UInt64"),
    ]
    .into_iter()
    .map(|(kind, name)| RangeIntegerDeclarationV1 {
        kind,
        declaration: support::symbol(name, DeclarationKind::BuiltinType),
    })
    .collect::<Vec<_>>();
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &[],
    };
    let admitted =
        validate_range_request_v1(&request, &context).expect("plain unselected Range admission");
    let output = render_swift_range_v1(&admitted, &options)
        .expect("same ordinary graph under imported allowance");
    assert_eq!(
        output,
        render_swift_v1(&request, &options, &validation).unwrap()
    );
}

#[test]
fn registered_host_companions_follow_actual_graph_constructor_visibility() {
    let (mut request, options, validation) = nominal::inputs();
    let support = nominal::resource_inputs(&request);
    let probe = Probe(RenderControlStateV1::Continue);
    let render = |request: &TypeEmissionRequest| {
        let options = SourceTargetRenderOptionsV1 {
            structural: &options,
            binding: &support::binding(),
            resource_inputs: &support,
            internal_hasher: None,
            control: SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            },
        };
        let owned = render_swift_source_types_v1(request, &options, &validation).unwrap();
        let output = owned.read(&options.control).unwrap();
        let source = output
            .rendered
            .files
            .iter()
            .find(|f| f.path.ends_with("Types.swift"))
            .unwrap();
        String::from_utf8(source.bytes.clone()).unwrap()
    };
    let public = render(&request);
    assert!(
        public.contains("public let entry410c0_0: RegisteredLeafV1<LUInt64, LwyNominalValue410>")
    );
    assert!(public.contains("public func call420c0_0(_ context: borrowing CallContextV1) throws -> Call<LwyNominalValue420>"));
    assert!(!public.contains("public let entry420c2_0"));
    assert!(public.contains("public let entry410c1_0: RegisteredLeafV1<CoreList<CoreNominalShape<LwyNominal410>>, LwyNominalValue410>"));
    assert!(public.contains("public func call410c1_0(_ context: borrowing CallContextV1, _ value: CoreList<CoreNominalShape<LwyNominal410>>) throws -> Call<LwyNominalValue410>"));
    assert!(public.contains("operation: 5, body: 5, role: .caseMake, helpers: [5]"));
    assert!(public.contains("helper: 5, module: 1, body: 5"));
    assert!(public.contains("operation: 2, body: 2, role: .caseMake, helpers: [2]"));
    assert!(public.contains("operation: 4, body: 4, role: .caseMake, helpers: [4]"));
    assert!(public.contains("func element410c1_0(_ index: LUInt64) throws -> LwyNominalValue410?"));
    assert!(public.contains(
        "binder.nominalListArgument(definitions.a410c1_0, element: definitions.witness410())"
    ));
    let node = request
        .graph
        .nodes
        .iter_mut()
        .find(|n| n.id == TypeId(410))
        .unwrap();
    let TypeShape::Union { cases, .. } = &mut node.shape else {
        panic!("Tree union")
    };
    cases[0].constructor_visibility = Visibility::Private;
    cases[1].constructor_visibility = Visibility::Private;
    let private = render(&request);
    assert!(!private.contains("public let entry410c0_0"));
    assert!(!private.contains("public let entry410c1_0"));
    assert!(private.contains("public let entry420c0_0"));
}
