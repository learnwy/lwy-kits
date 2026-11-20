//! Real preparation and emitter H, without inventing a selected Source codec index.
use super::*;
use crate::semantic::{codec_plan::*, request::*, target_types::*};

fn selected(root: u32, profile: CodecProfile) -> CodecRequest {
    CodecRequest {
        root: TypeId(root),
        identity: CodecIdentity {
            edition: "L1".into(),
            package: "synthetic".into(),
            module: "fixture".into(),
            root_type: format!("Wire{root}"),
            profile,
            schema_version: 7,
        },
        newtype_conversions: vec![],
    }
}
fn inputs() -> (
    TypeEmissionRequest,
    TargetRenderOptionsV1,
    RenderValidationContext,
) {
    let (mut request, options, validation) = fixture::inputs();
    for (id, shape) in [
        (5, TypeShape::List(TypeId(81))),
        (90, TypeShape::Scalar(ScalarKind::Int32)),
        (24, TypeShape::Nullable(TypeId(81))),
        (400, TypeShape::Presence(TypeId(24))),
        (410, TypeShape::Tuple(vec![TypeId(7), TypeId(81)])),
        (420, TypeShape::List(TypeId(410))),
        (
            430,
            TypeShape::Array {
                element: TypeId(81),
                length: 0,
            },
        ),
        (
            440,
            TypeShape::Outcome {
                success: TypeId(7),
                error: TypeId(81),
            },
        ),
        (450, TypeShape::Scalar(ScalarKind::Json)),
        (470, TypeShape::Tuple(vec![TypeId(81), TypeId(81)])),
    ] {
        request.graph.nodes.push(TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape,
            derives: vec![],
        });
        request.graph.roots.push(TypeId(id));
    }
    for root in [7, 400, 410, 420, 430, 440, 450] {
        request
            .codecs
            .push(selected(root, CodecProfile::PortableJsonV1));
    }
    request
        .codecs
        .push(selected(90, CodecProfile::LegacyDeclV1));
    request
        .codecs
        .push(selected(90, CodecProfile::CheckedLegacyV1));
    request
        .codecs
        .push(selected(470, CodecProfile::PortableJsonV1));
    request.codecs.push(selected(5, CodecProfile::LegacyDeclV1));
    request
        .codecs
        .push(selected(5, CodecProfile::CheckedLegacyV1));
    (request, options, validation)
}
fn with_view<T>(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    run: impl FnOnce(
        &TypeEmissionRequest,
        &mut wire::closed_wire::Kernel<'_, '_>,
    ) -> Result<T, TargetResourceReadErrorV1>,
) -> T {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
    let binding = support::binding();
    let metadata = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let assembly = TargetTypeAssemblyOptionsV1 {
        structural: options,
        binding: &binding,
        resource_inputs: &metadata,
        internal_hasher: None,
    };
    let prepared =
        prepare_target_type_view_with_work_v1(request, &assembly, validation, &mut owner)
            .expect("actual shared codec preparation");
    prepared
        .with_checked_metadata(
            &mut owner,
            |request, _, _, k| run(request, k),
            rejection::resource,
        )
        .expect("actual original-owner codec emission")
}
#[test]
fn swift_codec_host_recipes_preserve_source_schema_domains_and_do_not_publish_source_indexes() {
    let (request, options, validation) = inputs();
    let output = with_view(&request, &options, &validation, |request, k| {
        let plans = super::super::codec::prepare(request, &[], options.package.symbol_limit, k)?;
        for plan in &plans {
            let root = plan.projection.root;
            let source = plan
                .projection
                .source_nodes
                .iter()
                .find(|entry| entry.type_id == root)
                .unwrap();
            assert_eq!(source.schema_id, plan.projection.descriptor.root);
            assert!(
                plan.nodes
                    .iter()
                    .all(|id| request.graph.nodes.iter().any(|node| node.id == *id))
            );
            // A fixed zero-length array must still retain and qualify its child recipe.
            if root == TypeId(430) {
                assert!(plan.nodes.contains(&TypeId(81)));
            }
            if root == TypeId(470) || root == TypeId(5) {
                let child = plan
                    .projection
                    .source_nodes
                    .iter()
                    .find(|entry| entry.type_id == TypeId(81))
                    .unwrap()
                    .schema_id;
                match &plan.projection.descriptor.definitions[&source.schema_id] {
                    SchemaNode::Tuple(children) => assert_eq!(
                        children,
                        &[child, child],
                        "both tuple edges retain the same source child"
                    ),
                    SchemaNode::Array { element, length } => {
                        assert_eq!(*element, child);
                        assert_eq!(*length, None);
                        assert!(
                            source.schema_id < child,
                            "sparse source IDs put the list before its scalar child"
                        );
                    }
                    _ => panic!("selected shared/reordered graph"),
                }
                assert_eq!(
                    plan.projection.descriptor.definitions.len(),
                    2,
                    "one root and one shared source child, not host duplication"
                );
            }
        }
        emission::emit(request, &options, &[], &[], k).map(|output| output.types)
    });
    assert!(output.api.operations.iter().all(|op| !op.role.is_codec()));
    assert!(
        !output
            .rendered
            .files
            .iter()
            .any(|file| file.path == "lwy.target-type-resource.v1.json")
    );
    // Public routes keep their real index/context gap instead of presenting this host H as Source.
    let error = super::super::pipeline::driver::render_swift_v1(&request, &options, &validation)
        .unwrap_err();
    assert_eq!(error.code, RenderRejectCode::ContractMismatch);
    assert_eq!(error.issue, ValidationIssue::Kind);
    export(&output);
}
fn export(output: &TargetTypesV1) {
    let Some(root) = std::env::var_os("LWY_SWIFT_CODEC_OUT") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    for file in &output.rendered.files {
        let path = root.join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &file.bytes).unwrap();
    }
    std::fs::write(
        root.join("CodecConsumer.swift"),
        include_str!("../../../../../tests/semantic_swift/CodecConsumer.swift.in"),
    )
    .unwrap();
}
