//! Synthetic H metadata for real public ordinary-sum factories and APP owners.
use super::*;
mod contracts;

pub(super) fn with_sum(
    kind: BindingConstructorKindV1,
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    fixture(|base, options, validation| {
        let mut request = base.clone();
        // Eight Outcome entries carry independent wrapper/helper/representation
        // contracts. Keep this larger, finite metadata witness on one original
        // owner; the small Boolean fixture's limit is not its input budget.
        request.limits.steps = 100_000_000;
        let (label, shape, cases): (_, _, &[(&str, bool)]) = match kind {
            BindingConstructorKindV1::Option => (
                "Option",
                TypeShape::Option(TypeId(17)),
                &[("none", false), ("some", true)],
            ),
            BindingConstructorKindV1::Nullable => (
                "Nullable",
                TypeShape::Nullable(TypeId(17)),
                &[("null", false), ("value", true)],
            ),
            BindingConstructorKindV1::Presence => (
                "Presence",
                TypeShape::Presence(TypeId(17)),
                &[("absent", false), ("present", true)],
            ),
            BindingConstructorKindV1::Result => (
                "Result",
                TypeShape::Result {
                    ok: TypeId(17),
                    error: TypeId(17),
                },
                &[("ok", true), ("err", true)],
            ),
            BindingConstructorKindV1::Outcome => (
                "Outcome",
                TypeShape::Outcome {
                    success: TypeId(17),
                    error: TypeId(17),
                },
                &[
                    ("success", true),
                    ("failure", true),
                    ("denied", false),
                    ("cancelled", false),
                    ("deadline", false),
                    ("unavailable", false),
                ],
            ),
            _ => panic!("ordinary sum fixture"),
        };
        for (id, shape) in [(17, TypeShape::Scalar(ScalarKind::Bool)), (19, shape)] {
            request.graph.nodes.push(TypeNode {
                id: TypeId(id),
                origin: OriginId(1),
                derives: vec![],
                shape,
            });
        }
        request.graph.roots = vec![TypeId(19), TypeId(17)];
        let symbol = |name: &str| RenderSymbolId {
            declaration_path: vec![name.into()],
            kind: DeclarationKind::BuiltinType,
            ..frame()
        };
        let boolean = symbol("Bool");
        let unit = symbol("Unit");
        let sum = symbol(label);
        let logical_bool = DeclType::Named {
            symbol: boolean.clone(),
            args: vec![],
        };
        let logical_unit = DeclType::Named {
            symbol: unit.clone(),
            args: vec![],
        };
        let arity = if matches!(
            kind,
            BindingConstructorKindV1::Result | BindingConstructorKindV1::Outcome
        ) {
            2
        } else {
            1
        };
        let logical_sum = DeclType::Named {
            symbol: sum.clone(),
            args: (0..arity)
                .map(|_| DeclArgument::Type(logical_bool.clone()))
                .collect(),
        };
        let graph_bool = TargetTypeRefV1::Graph(TypeId(17));
        // Unit is the real carried support result of Release, not an extra
        // source graph value with an omitted required Make operation.
        let graph_unit = TargetTypeRefV1::Library {
            declaration: unit.clone(),
            arguments: vec![],
        };
        let graph_sum = TargetTypeRefV1::Graph(TypeId(19));
        let mut entries = Vec::new();
        for (name, payload) in cases {
            entries.push((
                ValueOperationRoleV1::CaseMake,
                Some(*name),
                *name,
                if *payload {
                    Some((&logical_bool, &graph_bool, Ownership::Borrow))
                } else {
                    None
                },
                &logical_sum,
                &graph_sum,
            ));
        }
        entries.push((
            ValueOperationRoleV1::Clone,
            None,
            "cloneValue",
            Some((&logical_sum, &graph_sum, Ownership::Borrow)),
            &logical_sum,
            &graph_sum,
        ));
        entries.push((
            ValueOperationRoleV1::Release,
            None,
            "releaseValue",
            Some((&logical_sum, &graph_sum, Ownership::Own)),
            &logical_unit,
            &graph_unit,
        ));
        let declarations: Vec<_> = entries
            .iter()
            .map(|(_, _, _, parameter, result, _)| DeclSignature {
                parameters: parameter
                    .iter()
                    .map(|(ty, _, ownership)| ParameterDecl {
                        name: "value".into(),
                        ty: (*ty).clone(),
                        ownership: *ownership,
                    })
                    .collect(),
                returns: (*result).clone(),
                ..signature()
            })
            .collect();
        let signatures: Vec<_> = entries
            .iter()
            .map(
                |(_, _, _, parameter, _, result)| ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    convention: TargetConventionV1::Leaf,
                    parameters: parameter
                        .iter()
                        .map(|(_, ty, ownership)| TargetParameterV1 {
                            r#type: (*ty).clone(),
                            ownership: *ownership,
                        })
                        .collect(),
                    returns: (*result).clone(),
                    return_ownership: ReturnOwnership::Value,
                },
            )
            .collect();
        let runtime = &options.bound.structural.package.dependencies[0];
        let selections: Vec<_> = declarations
            .iter()
            .enumerate()
            .map(|(index, signature)| {
                let (role, _, _, _, _, _) = entries[index];
                let wrapper_member = if role == ValueOperationRoleV1::Release {
                    "release"
                } else {
                    "leaf"
                };
                let (helper_owner, helper_member) = match role {
                    ValueOperationRoleV1::Clone => ("RootBindingsV1", "clone"),
                    ValueOperationRoleV1::Release => ("RootBindingsV1", "release"),
                    _ => match kind {
                        BindingConstructorKindV1::Result => {
                            ("StoredResultBindingsV1", cases[index].0)
                        }
                        BindingConstructorKindV1::Outcome => ("NominalSumCaseBindingsV1", "make"),
                        _ => (
                            "AbsenceBindingsV1",
                            if index == 0 { "empty" } else { "present" },
                        ),
                    },
                };
                let wrapper = contracts::selection(
                    &format!("sum-wrapper-{index}"),
                    "GeneratedModuleBinderV1",
                    wrapper_member,
                    signature,
                    runtime,
                    &mut request.helper_contracts,
                );
                let helper = contracts::selection(
                    &format!("sum-helper-{index}"),
                    helper_owner,
                    helper_member,
                    signature,
                    runtime,
                    &mut request.helper_contracts,
                );
                let representation = contracts::selection(
                    &format!("sum-representation-{index}"),
                    "GeneratedModuleBinderV1",
                    "declareValue",
                    signature,
                    runtime,
                    &mut request.helper_contracts,
                );
                (wrapper, helper, representation)
            })
            .collect();
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        let positions: Vec<Vec<_>> = signatures
            .iter()
            .zip(&selections)
            .map(|(signature, (_, _, binding))| {
                let mut positions: Vec<_> = signature
                    .parameters
                    .iter()
                    .map(|parameter| GeneratedBodyRepresentationInputV1 {
                        value: GeneratedBodyValueV1::TypeParameter(parameter),
                        revision: &binding.contract,
                        binding,
                    })
                    .collect();
                positions.push(GeneratedBodyRepresentationInputV1 {
                    value: GeneratedBodyValueV1::TypeReturn {
                        r#type: &signature.returns,
                        ownership: signature.return_ownership,
                    },
                    revision: &binding.contract,
                    binding,
                });
                positions
            })
            .collect();
        let wrappers: Vec<_> = signatures
            .iter()
            .zip(&positions)
            .zip(&selections)
            .map(
                |((signature, positions), (binding, _, _))| GeneratedBodyAdapterInputV1 {
                    binding,
                    signature: GeneratedBodySignatureV1::TypeOperation(signature),
                    representations: positions,
                },
            )
            .collect();
        let helpers: Vec<_> = wrappers
            .iter()
            .zip(&selections)
            .map(|(wrapper, (_, binding, _))| GeneratedBodyAdapterInputV1 {
                binding,
                ..*wrapper
            })
            .collect();
        let representations: Vec<_> = positions.iter().flatten().copied().collect();
        let implementations: Vec<_> = entries
            .iter()
            .map(|(_, _, name, _, _, _)| TargetSymbol {
                name: format!("{name}Body"),
                ..options.body.factories[0].export.clone()
            })
            .collect();
        let paths: Vec<Vec<String>> = entries
            .iter()
            .map(|(_, _, name, _, _, _)| vec![(*name).into(), "compiler".into()])
            .collect();
        let definitions: Vec<_> = entries
            .iter()
            .enumerate()
            .map(
                |(index, (role, member, _, _, _, _))| GeneratedBodyDefinitionV1 {
                    entry: GeneratedBodyEntryV1::TypeOperation {
                        type_id: TypeId(19),
                        role: *role,
                        member: *member,
                    },
                    signature: GeneratedBodySignatureV1::TypeOperation(&signatures[index]),
                    factory: options.body.factories[0].export,
                    implementation: &implementations[index],
                    member_path: &paths[index],
                    wrapper: wrappers[index],
                    helpers: &helpers[index..index + 1],
                    control: None,
                    origin: OriginId(1),
                },
            )
            .collect();
        let types = [
            BindingTypeInputV1 {
                source: &logical_bool,
                target: &graph_bool,
            },
            BindingTypeInputV1 {
                source: &logical_unit,
                target: &graph_unit,
            },
            BindingTypeInputV1 {
                source: &logical_sum,
                target: &graph_sum,
            },
        ];
        let scalars = [
            BindingScalarInputV1 {
                kind: ScalarKind::Bool,
                declaration: &boolean,
            },
            BindingScalarInputV1 {
                kind: ScalarKind::Unit,
                declaration: &unit,
            },
        ];
        let constructors = [BindingConstructorInputV1 {
            declaration: &sum,
            kind,
        }];
        let facts = TargetBindingPreInputsV1 {
            types: &types,
            scalars: &scalars,
            constructors: &constructors,
            helpers: &request.helper_contracts,
            ..*options.bound.binding_input.facts
        };
        let inputs = TargetResourceInputsV1 {
            declarations: [
                (boolean.clone(), 0),
                (unit.clone(), 0),
                (sum.clone(), arity),
            ]
            .into_iter()
            .map(|(symbol, arity)| DeclarationBindingV1 {
                symbol,
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: (0..arity)
                        .map(|index| TypeParameterDecl {
                            name: format!("T{index}"),
                            bounds: vec![],
                        })
                        .collect(),
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            })
            .collect(),
            support_types: vec![SupportTypeDefinitionV1 {
                reference: graph_unit.clone(),
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
            }],
        };
        let bound = TargetBoundRenderOptionsV1 {
            internal_hasher: options.bound.internal_hasher,
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                facts: &facts,
                ..options.bound.binding_input
            },
            ..*options.bound
        };
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            representations: &representations,
            contracts: &request.helper_contracts,
            ..*options.body
        };
        run(
            &request,
            &TargetGeneratedBoundRenderOptionsV1 {
                bound: &bound,
                body: &body,
            },
            validation,
        );
    });
}
