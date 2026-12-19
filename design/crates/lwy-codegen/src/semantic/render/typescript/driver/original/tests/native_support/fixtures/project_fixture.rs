//! Synthetic H metadata for real public ordinary-sum factories and APP owners.
use crate::semantic::render::typescript::driver::original::tests::*;
mod contracts;
mod shapes;
mod selections;
mod body;

fn with_mode(
    kind: BindingConstructorKindV1,
    tag: bool,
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
        let (label, shape, cases, tag_symbol) = shapes::select(kind, tag);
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
        let sum = if tag { tag_symbol } else { symbol(label) };
        let logical_bool = DeclType::Named {
            symbol: boolean.clone(),
            args: vec![],
        };
        let logical_unit = DeclType::Named {
            symbol: unit.clone(),
            args: vec![],
        };
        let arity = if tag {
            0
        } else if matches!(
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
        let native_symbol = symbol(if tag {
            "HTagIndex"
        } else if kind == BindingConstructorKindV1::Result {
            "HNativeHostResult"
        } else {
            "HNativeOptional"
        });
        let logical_native = DeclType::Named {
            symbol: native_symbol.clone(),
            args: if tag {
                vec![]
            } else {
                (0..if kind == BindingConstructorKindV1::Result {
                    2
                } else {
                    1
                })
                    .map(|_| DeclArgument::Type(logical_bool.clone()))
                    .collect()
            },
        };
        let native_view = TargetTypeRefV1::Library {
            declaration: native_symbol.clone(),
            arguments: if tag {
                vec![]
            } else {
                (0..if kind == BindingConstructorKindV1::Result {
                    2
                } else {
                    1
                })
                    .map(|_| graph_bool.clone())
                    .collect()
            },
        };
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
        entries.push((
            ValueOperationRoleV1::Project,
            None,
            "projectValue",
            Some((&logical_sum, &graph_sum, Ownership::Borrow)),
            &logical_native,
            &native_view,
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
        let mut structural = options.bound.structural.clone();
        for dependency in &mut structural.package.dependencies {
            dependency.content =
                Digest("b7fb3bad5628f5c012f86aa7618eaae9b2fea649f144cf20db7d13c768557c6f".into());
        }
        let runtime = &structural.package.dependencies[0];
        let roles: Vec<_> = entries.iter().map(|e| e.0).collect();
        let case_names: Vec<_> = cases.iter().map(|c| c.0).collect();
        let selections = selections::select(
            &mut request,
            runtime,
            &declarations,
            &roles,
            &case_names,
            kind,
            tag,
        );
        let project = selections.last().unwrap();
        let container = contracts::selection(
            "native-project-container",
            "GeneratedModuleBinderV1",
            if tag {
                "nominalSum"
            } else if kind == BindingConstructorKindV1::Result {
                "result"
            } else {
                "absence"
            },
            declarations.last().unwrap(),
            runtime,
            &mut request.helper_contracts,
        );
        let boolean_issuer = contracts::selection(
            "native-project-element",
            "GeneratedModuleBinderV1",
            "boolean",
            declarations.last().unwrap(),
            runtime,
            &mut request.helper_contracts,
        );
        structural.bindings = vec![
            project.1.clone(),
            project.2.clone(),
            container.clone(),
            boolean_issuer,
        ];
        request.helper_contracts.sort_by(|a, b| a.id.cmp(&b.id));
        let keys: Vec<_> = entries.iter().map(|e| (e.0, e.1, e.2)).collect();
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
        let mut scalars = vec![
            BindingScalarInputV1 {
                kind: ScalarKind::Bool,
                declaration: &boolean,
            },
            BindingScalarInputV1 {
                kind: ScalarKind::Unit,
                declaration: &unit,
            },
        ];
        if tag {
            scalars.push(BindingScalarInputV1 {
                kind: ScalarKind::UInt32,
                declaration: &native_symbol,
            });
        }
        let constructors = if tag {
            vec![]
        } else {
            vec![
                BindingConstructorInputV1 {
                    declaration: &sum,
                    kind,
                },
                BindingConstructorInputV1 {
                    declaration: &native_symbol,
                    kind: if kind == BindingConstructorKindV1::Result {
                        BindingConstructorKindV1::Result
                    } else {
                        BindingConstructorKindV1::Option
                    },
                },
            ]
        };
        let facts = TargetBindingPreInputsV1 {
            package: &structural.package,
            types: &types,
            scalars: &scalars,
            constructors: &constructors,
            helpers: &request.helper_contracts,
            ..*options.bound.binding_input.facts
        };
        let mut inputs = TargetResourceInputsV1 {
            declarations: [
                (boolean.clone(), 0),
                (unit.clone(), 0),
                (sum.clone(), arity),
                (
                    native_symbol.clone(),
                    if tag {
                        0
                    } else if kind == BindingConstructorKindV1::Result {
                        2
                    } else {
                        1
                    },
                ),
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
            support_types: vec![
                SupportTypeDefinitionV1 {
                    reference: native_view.clone(),
                    origin: OriginId(1),
                    derives: vec![],
                    shape: if tag {
                        SupportTypeShapeV1::Scalar(ScalarKind::UInt32)
                    } else if kind == BindingConstructorKindV1::Result {
                        SupportTypeShapeV1::Result {
                            ok: graph_bool.clone(),
                            error: graph_bool.clone(),
                        }
                    } else {
                        SupportTypeShapeV1::Option(graph_bool.clone())
                    },
                },
                SupportTypeDefinitionV1 {
                    reference: graph_unit.clone(),
                    origin: OriginId(1),
                    derives: vec![],
                    shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
                },
            ],
        };
        let mut helper_source = frame();
        helper_source.kind = DeclarationKind::Function;
        helper_source.declaration_path = vec!["HNativeProjectionSource".into()];
        inputs.declarations.push(DeclarationBindingV1 {
            symbol: helper_source,
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable {
                signature: declarations.last().unwrap().clone(),
            },
        });
        let bound = TargetBoundRenderOptionsV1 {
            internal_hasher: options.bound.internal_hasher,
            resource_inputs: &inputs,
            structural: &structural,
            binding_input: TargetBindingRenderInputV1 {
                facts: &facts,
                ..options.bound.binding_input
            },
            ..*options.bound
        };
        body::emit(
            &request,
            &bound,
            options.body,
            &signatures,
            &selections,
            &container,
            &keys,
            run,
            validation,
        );
    });
}

pub(in crate::semantic::render::typescript::driver::original::tests::native_support) fn with_project(
    kind: BindingConstructorKindV1,
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    with_mode(kind, false, run)
}
pub(in crate::semantic::render::typescript::driver::original::tests::native_support) fn with_tag(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    with_mode(BindingConstructorKindV1::Option, true, run)
}
