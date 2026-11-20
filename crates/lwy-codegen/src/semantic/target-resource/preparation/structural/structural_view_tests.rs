//! Ordinary preparation uses the supplied graph, helpers and original meter only.
use super::super::preparation_test_support::*;
use super::super::super::*;
use crate::semantic::codec_plan::{CodecIdentity, CodecRequest};
use crate::semantic::{graph::*, render_control::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
use std::cell::Cell;
mod fixture;
mod control;
mod range;
use fixture::*;

struct Probe(Cell<RenderControlStateV1>, Cell<u64>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.1.set(self.1.get() + 1);
        self.0.get()
    }
}
fn code(result: Result<(), SourceTypeRenderErrorV1>) -> RenderRejectCode {
    match result.unwrap_err() {
        SourceTypeRenderErrorV1::Rejected(error) => error.code,
        error => panic!("expected structural rejection, got {error:?}"),
    }
}
fn admit(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
) -> Result<(), SourceTypeRenderErrorV1> {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(request, &control, None)?;
    drop(prepare_structural_target_type_view_with_work_v1(
        request, options, validation, &mut owner,
    )?);
    Ok(())
}

#[test]
fn ordinary_graph_helpers_opaque_and_layouts_traverse_without_a_request_binding() {
    let (request, options, validation) = ordinary();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    owner.unit().unwrap();
    let before = owner.performed();
    let original_work = std::ptr::from_ref(&owner.work);
    let mut checked = prepare_structural_target_type_view_with_work_v1(
        &request,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let node = checked
        .with_checked_graph(
            |graph, k| {
                assert!(std::ptr::eq(k.work, original_work));
                assert!(k.work.performed() > before);
                assert!(std::ptr::eq(graph.request(), &request));
                assert!(k.equal(
                    &graph.helpers()[0].symbols[0].signature,
                    &options.bindings[0].declaration
                )?);
                assert!(k.equal(&graph.layouts()[0], &options.layouts[0])?);
                let node = k
                    .find(&graph.request().graph.nodes, &TypeId(90), |n| &n.id)?
                    .ok_or(E::MissingReference)?;
                assert!(matches!(
                    node.shape,
                    TypeShape::LibraryOpaque {
                        role: OpaqueRole::Effect,
                        ..
                    }
                ));
                Ok::<_, E>(node)
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    checked.with_work(|owner| owner.unit()).unwrap();
    assert_eq!(node.id, TypeId(90));
    drop(checked);
    assert!(owner.performed() > before);
    owner.poll().unwrap();
}

#[test]
fn malformed_refs_derives_opaque_helpers_and_codec_keep_frozen_error_classes() {
    let (request, options, validation) = ordinary();
    admit(&request, &options, &validation).unwrap();
    for case in 0..8 {
        let mut request = request.clone();
        let mut options = options.clone();
        let mut validation = validation.clone();
        let expected = match case {
            0 => {
                request.graph.nodes[0].shape = TypeShape::List(TypeId(999));
                RenderRejectCode::GraphInvalid
            }
            1 => {
                request.graph.nodes[0].derives.push(Derive {
                    protocol: "Imagined".into(),
                    codec_profile: None,
                });
                RenderRejectCode::GraphInvalid
            }
            2 => {
                validation.opaque_declarations.clear();
                RenderRejectCode::ContractMismatch
            }
            3 => {
                options.bindings[0].requirement.symbols = vec!["absent".into()];
                RenderRejectCode::MissingHelper
            }
            4 => {
                options.bindings[0].requirement.revision = revision("other");
                RenderRejectCode::ContractMismatch
            }
            5 => {
                request.helper_contracts[0].symbols[0].signature.returns = DeclType::Parameter(0);
                RenderRejectCode::GraphInvalid
            }
            6 => {
                options.layouts[0].slots[0].kind = FrameSlotKindV1::Value(TypeId(999));
                RenderRejectCode::GraphInvalid
            }
            _ => {
                request.graph.nodes[0].shape = TypeShape::Scalar(ScalarKind::Regex);
                request.graph.nodes[0].derives.push(Derive {
                    protocol: "Serializable".into(),
                    codec_profile: Some(CodecProfile::PortableJsonV1),
                });
                RenderRejectCode::UnsupportedCodec
            }
        };
        assert_eq!(
            code(admit(&request, &options, &validation)),
            expected,
            "case {case}"
        );
    }
}

#[test]
fn nominal_productive_recursion_and_original_ids_keep_real_graph_meaning() {
    let (mut request, mut options, validation) = ordinary();
    request.helper_contracts.clear();
    options.bindings.clear();
    options.opaque.clear();
    options.layouts.clear();
    let tree = symbol("Tree", DeclarationKind::Record);
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(100),
            origin: OriginId(1),
            shape: TypeShape::Record {
                identity: ConcreteTypeIdentity {
                    declaration: tree,
                    type_arguments: vec![],
                    const_arguments: vec![3],
                    argument_order: vec![crate::semantic::graph::NominalArgumentV1::Length],
                },
                fields: vec![RenderedField {
                    name: "children".into(),
                    wire_name: "children".into(),
                    ty: TypeId(9),
                    optional: false,
                    visibility: Visibility::Public,
                    origin: OriginId(1),
                }],
            },
            derives: vec![Derive {
                protocol: "Eq".into(),
                codec_profile: None,
            }],
        },
        TypeNode {
            id: TypeId(9),
            origin: OriginId(1),
            shape: TypeShape::List(TypeId(100)),
            derives: vec![],
        },
    ];
    request.graph.roots = vec![TypeId(100)];
    admit(&request, &options, &validation).unwrap();
    let mut duplicate = request.graph.nodes[0].clone();
    duplicate.id = TypeId(77);
    request.graph.nodes.push(duplicate);
    assert_eq!(
        code(admit(&request, &options, &validation)),
        RenderRejectCode::GraphInvalid
    );
    request.graph.nodes.pop();
    request.graph.nodes[1].shape = TypeShape::Newtype {
        identity: ConcreteTypeIdentity {
            declaration: symbol("Loop", DeclarationKind::Newtype),
            type_arguments: vec![],
            const_arguments: vec![],
            argument_order: vec![],
        },
        underlying: TypeId(100),
    };
    assert_eq!(
        code(admit(&request, &options, &validation)),
        RenderRejectCode::GraphInvalid
    );
}

#[test]
fn ordinary_codec_projection_uses_the_existing_controlled_planner() {
    let (mut request, options, validation) = ordinary();
    request.codecs.push(CodecRequest {
        root: TypeId(17),
        identity: CodecIdentity {
            package: "fixture".into(),
            edition: "L1".into(),
            module: "fixture".into(),
            root_type: "Bool".into(),
            schema_version: 1,
            profile: CodecProfile::PortableJsonV1,
        },
        newtype_conversions: vec![],
    });
    admit(&request, &options, &validation).unwrap();
    request.codecs.push(request.codecs[0].clone());
    assert_eq!(
        code(admit(&request, &options, &validation)),
        RenderRejectCode::ContractMismatch
    );
}

#[test]
fn structural_signature_metadata_does_not_weaken_bound_external_body_checks() {
    let (mut request, mut options, validation) = ordinary();
    let unit = symbol("Unit", DeclarationKind::BuiltinType);
    let returns = DeclType::Named {
        symbol: unit.clone(),
        args: vec![],
    };
    request.helper_contracts[0].symbols[0].signature.returns = returns.clone();
    options.bindings[0].declaration.returns = returns.clone();
    options.opaque[0].operations[0].declaration.returns = returns;
    admit(&request, &options, &validation).unwrap();
    // Only this explicit bound contrast supplies the existing real fixture binding
    // and declaration table. The ordinary route above received neither.
    let binding = binding();
    let mut inputs = TargetResourceInputsV1 {
        declarations: vec![
            DeclarationBindingV1 {
                symbol: options.opaque[0].declaration.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![TypeParameterDecl {
                        name: "T".into(),
                        bounds: vec![],
                    }],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            },
            DeclarationBindingV1 {
                symbol: unit,
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            },
        ],
        support_types: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let assembly = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &options,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let checked =
        prepare_target_type_view_with_work_v1(&request, &assembly, &validation, &mut owner)
            .unwrap();
    checked
        .with_checked_graph(
            &mut owner,
            |graph, k| {
                assert!(k.equal(
                    &graph.helpers()[0].symbols[0].signature,
                    &options.bindings[0].declaration
                )?);
                Ok::<_, E>(())
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    drop(checked);
    // A supplied body still enforces its real arity in the full preparation path.
    let mut bad_request = request.clone();
    let mut bad_options = options.clone();
    let bad_return = DeclType::Named {
        symbol: inputs.declarations[1].symbol.clone(),
        args: vec![DeclArgument::Type(DeclType::Tuple(vec![]))],
    };
    bad_request.helper_contracts[0].symbols[0].signature.returns = bad_return.clone();
    bad_options.bindings[0].declaration.returns = bad_return.clone();
    bad_options.opaque[0].operations[0].declaration.returns = bad_return;
    let bad_assembly = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &bad_options,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let mut bad_owner = SourceTargetWorkV1::new(&bad_request, &control, None).unwrap();
    assert_eq!(
        code(
            prepare_target_type_view_with_work_v1(
                &bad_request,
                &bad_assembly,
                &validation,
                &mut bad_owner,
            )
            .map(drop)
        ),
        RenderRejectCode::GraphInvalid
    );
    drop(bad_owner);
    inputs.declarations.pop();
    let assembly = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &options,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert_eq!(
        code(
            prepare_target_type_view_with_work_v1(&request, &assembly, &validation, &mut owner)
                .map(drop)
        ),
        RenderRejectCode::GraphInvalid
    );
}
