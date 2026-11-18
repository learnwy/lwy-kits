//! H nominal identities and package bindings are explicit synthetic fixture inputs.
use super::*;
mod ports;
pub(in crate::semantic::render::typescript::driver::original::tests::native_support) fn run(
    run: impl FnOnce(
        &TypeEmissionRequest,
        &TargetGeneratedBoundRenderOptionsV1<'_>,
        &RenderValidationContext,
    ),
) {
    crate::semantic::render::typescript::driver::original::tests::fixture(
        |base, options, validation| {
            let mut request = base.clone();
            // Eight real carried support bodies and seven independent ports exceed the small empty fixture budget.
            request.limits.steps = 100_000_000;
            request.graph.nodes.push(TypeNode {
                id: TypeId(17),
                origin: OriginId(1),
                shape: TypeShape::Scalar(ScalarKind::Bool),
                derives: vec![
                    Derive {
                        protocol: "Ord".into(),
                        codec_profile: None,
                    },
                    Derive {
                        protocol: "Debug".into(),
                        codec_profile: None,
                    },
                ],
            });
            request.graph.roots.push(TypeId(17));
            let symbol = |name: &str, kind| {
                let mut s = frame();
                s.kind = kind;
                s.declaration_path = vec![name.into()];
                s
            };
            let declarations = [
                symbol("HBool", DeclarationKind::BuiltinType),
                symbol("HOrder", DeclarationKind::Enum),
                symbol("HDebugLimits", DeclarationKind::Record),
                symbol("HText", DeclarationKind::BuiltinType),
                symbol("HSizeError", DeclarationKind::Enum),
                symbol("HDebugResult", DeclarationKind::BuiltinType),
                symbol("HDepth", DeclarationKind::BuiltinType),
                symbol("HBytes", DeclarationKind::BuiltinType),
            ];
            let mut logical: Vec<_> = declarations
                .iter()
                .map(|symbol| DeclType::Named {
                    symbol: symbol.clone(),
                    args: vec![],
                })
                .collect();
            let mut references = vec![TargetTypeRefV1::Graph(TypeId(17))];
            references.extend(
                declarations
                    .iter()
                    .skip(1)
                    .map(|d| TargetTypeRefV1::Library {
                        declaration: d.clone(),
                        arguments: vec![],
                    }),
            );
            logical[5] = DeclType::Named {
                symbol: declarations[5].clone(),
                args: vec![
                    DeclArgument::Type(logical[3].clone()),
                    DeclArgument::Type(logical[4].clone()),
                ],
            };
            references[5] = TargetTypeRefV1::Library {
                declaration: declarations[5].clone(),
                arguments: vec![references[3].clone(), references[4].clone()],
            };
            let identity = |index: usize| ProjectedIdentityV1 {
                declaration: declarations[index].clone(),
                type_arguments: vec![],
                const_arguments: vec![],
                argument_order: vec![],
            };
            let case = |name: &str| EnumCase {
                name: name.into(),
                wire_name: name.into(),
                constructor_visibility: Visibility::Public,
            };
            let field = |name: &str, index: usize| ProjectedFieldV1 {
                name: name.into(),
                wire_name: name.into(),
                ty: references[index].clone(),
                optional: false,
                visibility: Visibility::Public,
                origin: OriginId(1),
            };
            let shapes = vec![
                SupportTypeShapeV1::Enum {
                    identity: identity(1),
                    cases: vec![case("less"), case("equal"), case("greater")],
                },
                SupportTypeShapeV1::Record {
                    identity: identity(2),
                    fields: vec![field("max_depth", 6), field("max_bytes", 7)],
                },
                SupportTypeShapeV1::Scalar(ScalarKind::String),
                SupportTypeShapeV1::Enum {
                    identity: identity(4),
                    cases: vec![case("limit")],
                },
                SupportTypeShapeV1::Result {
                    ok: references[3].clone(),
                    error: references[4].clone(),
                },
                SupportTypeShapeV1::Scalar(ScalarKind::UInt32),
                SupportTypeShapeV1::Scalar(ScalarKind::UInt64),
            ];
            let mut inputs = TargetResourceInputsV1 {
                declarations: declarations
                    .iter()
                    .map(|s| DeclarationBindingV1 {
                        symbol: s.clone(),
                        origin: OriginId(1),
                        body: DeclarationBodyV1::Type {
                            type_parameters: if s == &declarations[5] {
                                vec![
                                    TypeParameterDecl {
                                        name: "T".into(),
                                        bounds: vec![],
                                    },
                                    TypeParameterDecl {
                                        name: "E".into(),
                                        bounds: vec![],
                                    },
                                ]
                            } else {
                                vec![]
                            },
                            const_parameters: vec![],
                            codec_profile_parameters: vec![],
                        },
                    })
                    .collect(),
                support_types: references
                    .iter()
                    .skip(1)
                    .zip(shapes)
                    .map(|(r, shape)| SupportTypeDefinitionV1 {
                        reference: r.clone(),
                        origin: OriginId(1),
                        derives: vec![],
                        shape,
                    })
                    .collect(),
            };
            let facts_types: Vec<_> = logical
                .iter()
                .zip(&references)
                .map(|(source, target)| BindingTypeInputV1 { source, target })
                .collect();
            let scalar: Vec<_> = [
                (0, ScalarKind::Bool),
                (3, ScalarKind::String),
                (6, ScalarKind::UInt32),
                (7, ScalarKind::UInt64),
            ]
            .into_iter()
            .map(|(index, kind)| BindingScalarInputV1 {
                kind,
                declaration: &declarations[index],
            })
            .collect();
            let constructors = [BindingConstructorInputV1 {
                declaration: &declarations[5],
                kind: BindingConstructorKindV1::Result,
            }];
            let params = |indices: &[usize]| {
                indices
                    .iter()
                    .enumerate()
                    .map(|(i, index)| ParameterDecl {
                        name: format!("p{i}"),
                        ty: logical[*index].clone(),
                        ownership: Ownership::Borrow,
                    })
                    .collect()
            };
            let source = [
                DeclSignature {
                    parameters: params(&[0, 0]),
                    returns: logical[1].clone(),
                    ..signature()
                },
                DeclSignature {
                    parameters: params(&[0, 2]),
                    returns: logical[5].clone(),
                    ..signature()
                },
            ];
            let signatures = [
                ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    convention: TargetConventionV1::Leaf,
                    parameters: vec![
                        TargetParameterV1 {
                            r#type: references[0].clone(),
                            ownership: Ownership::Borrow
                        };
                        2
                    ],
                    returns: references[1].clone(),
                    return_ownership: ReturnOwnership::Value,
                },
                ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    convention: TargetConventionV1::Leaf,
                    parameters: vec![
                        TargetParameterV1 {
                            r#type: references[0].clone(),
                            ownership: Ownership::Borrow,
                        },
                        TargetParameterV1 {
                            r#type: references[2].clone(),
                            ownership: Ownership::Borrow,
                        },
                    ],
                    returns: references[5].clone(),
                    return_ownership: ReturnOwnership::Value,
                },
            ];
            let mut structural = options.bound.structural.clone();
            for package in &mut structural.package.dependencies {
                package.content = Digest(
                    "b7fb3bad5628f5c012f86aa7618eaae9b2fea649f144cf20db7d13c768557c6f".into(),
                );
            }
            let runtime = structural
                .package
                .dependencies
                .iter()
                .find(|p| p.public_entry == "@learnwy/app-core/runtime")
                .unwrap()
                .clone();
            let bindings = ports::bindings(&mut request, &runtime, &source);
            for (index, signature) in source.iter().enumerate() {
                let mut symbol = frame();
                symbol.kind = DeclarationKind::Function;
                symbol.declaration_path = vec![format!("HNativeSource{index}")];
                inputs.declarations.push(DeclarationBindingV1 {
                    symbol,
                    origin: OriginId(1),
                    body: DeclarationBodyV1::Callable {
                        signature: signature.clone(),
                    },
                });
            }

            structural.bindings = bindings.clone();
            let facts = TargetBindingPreInputsV1 {
                package: &structural.package,
                types: &facts_types,
                scalars: &scalar,
                constructors: &constructors,
                result: &declarations[5],
                size_error: &declarations[4],
                helpers: &request.helper_contracts,
                ..*options.bound.binding_input.facts
            };
            let bound = TargetBoundRenderOptionsV1 {
                internal_hasher: options.bound.internal_hasher,
                resource_inputs: &inputs,
                structural: &structural,
                binding_input: TargetBindingRenderInputV1 {
                    facts: &facts,
                    ..options.bound.binding_input
                },
                binding: options.bound.binding,
            };
            ports::body(
                &request,
                &bound,
                options.body,
                &bindings,
                &signatures,
                run,
                validation,
            );
        },
    );
}
