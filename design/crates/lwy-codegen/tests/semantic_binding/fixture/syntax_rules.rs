use super::*;
pub(super) struct RuleData {
    pub signature: DeclSignature,
    pub args: Vec<DeclArgument>,
    pub finite: FiniteCallV1,
    pub leaf: &'static str,
    pub production: &'static str,
    pub allowed: Vec<SyntaxRuleV1>,
    pub nodes: Vec<TypeNode>,
    pub maps: Vec<(DeclType, TargetTypeRefV1)>,
    pub scalars: Vec<(ScalarKind, RenderSymbolId)>,
    pub constructors: Vec<(BindingConstructorKindV1, RenderSymbolId)>,
}
pub(super) fn rule_data(
    rule: SyntaxRuleV1,
    empty: bool,
    request: &mut TypeEmissionRequest,
) -> RuleData {
    let array = symbol("Array", DeclarationKind::BuiltinType);
    let result = symbol("Result", DeclarationKind::Union);
    let size_error = symbol("SizeError", DeclarationKind::Enum);
    let unit = ty("Unit");
    let i32 = ty("Int32");
    let bool_ty = ty("Bool");
    let string = ty("String");
    let mut signature = signature();
    signature.parameters.clear();
    signature.effects.clear();
    let (args, finite, leaf, production, allowed, nodes, maps, scalars, constructors) = match rule {
        SyntaxRuleV1::ArrayConstruct => {
            let n = if empty { 0 } else { 3 };
            let args = vec![DeclArgument::Type(i32.clone()), DeclArgument::Length(n)];
            signature.parameters = (0..n).map(|i| parameter(i32.clone(), i as usize)).collect();
            signature.returns = named(array.clone(), args.clone());
            (
                args,
                FiniteCallV1::ArrayConstruct,
                "A/new",
                "ArrayExpr",
                vec![SyntaxRuleV1::ArrayConstruct],
                vec![
                    node(
                        17,
                        TypeShape::Array {
                            element: TypeId(18),
                            length: n,
                        },
                    ),
                    node(18, TypeShape::Scalar(ScalarKind::Int32)),
                ],
                vec![
                    (
                        signature.returns.clone(),
                        TargetTypeRefV1::Graph(TypeId(17)),
                    ),
                    (i32.clone(), TargetTypeRefV1::Graph(TypeId(18))),
                ],
                vec![(
                    ScalarKind::Int32,
                    symbol("Int32", DeclarationKind::BuiltinType),
                )],
                vec![(BindingConstructorKindV1::Array, array.clone())],
            )
        }
        SyntaxRuleV1::TupleConstruct => {
            if empty {
                signature.returns = unit.clone();
                (
                    vec![],
                    FiniteCallV1::TupleConstruct,
                    "P/tuple",
                    "TupleExpr",
                    vec![SyntaxRuleV1::TupleConstruct, SyntaxRuleV1::TupleProject],
                    vec![node(17, TypeShape::Scalar(ScalarKind::Unit))],
                    vec![(unit.clone(), TargetTypeRefV1::Graph(TypeId(17)))],
                    vec![(
                        ScalarKind::Unit,
                        symbol("Unit", DeclarationKind::BuiltinType),
                    )],
                    vec![],
                )
            } else {
                signature.parameters =
                    vec![parameter(i32.clone(), 0), parameter(bool_ty.clone(), 1)];
                signature.returns = DeclType::Tuple(vec![i32.clone(), bool_ty.clone()]);
                (
                    vec![
                        DeclArgument::Type(i32.clone()),
                        DeclArgument::Type(bool_ty.clone()),
                    ],
                    FiniteCallV1::TupleConstruct,
                    "P/tuple",
                    "TupleExpr",
                    vec![SyntaxRuleV1::TupleConstruct, SyntaxRuleV1::TupleProject],
                    vec![
                        node(17, TypeShape::Tuple(vec![TypeId(18), TypeId(19)])),
                        node(18, TypeShape::Scalar(ScalarKind::Int32)),
                        node(19, TypeShape::Scalar(ScalarKind::Bool)),
                    ],
                    vec![
                        (
                            signature.returns.clone(),
                            TargetTypeRefV1::Graph(TypeId(17)),
                        ),
                        (i32.clone(), TargetTypeRefV1::Graph(TypeId(18))),
                        (bool_ty.clone(), TargetTypeRefV1::Graph(TypeId(19))),
                    ],
                    vec![
                        (
                            ScalarKind::Int32,
                            symbol("Int32", DeclarationKind::BuiltinType),
                        ),
                        (
                            ScalarKind::Bool,
                            symbol("Bool", DeclarationKind::BuiltinType),
                        ),
                    ],
                    vec![],
                )
            }
        }
        SyntaxRuleV1::TupleProject => {
            let receiver = DeclType::Tuple(vec![i32.clone(), bool_ty.clone()]);
            signature.parameters = vec![parameter(receiver.clone(), 0)];
            signature.returns = bool_ty.clone();
            (
                vec![
                    DeclArgument::Type(receiver.clone()),
                    DeclArgument::Length(1),
                ],
                FiniteCallV1::TupleProject(1),
                "P/tuple",
                "TupleExpr",
                vec![SyntaxRuleV1::TupleConstruct, SyntaxRuleV1::TupleProject],
                vec![
                    node(17, TypeShape::Scalar(ScalarKind::Bool)),
                    node(18, TypeShape::Tuple(vec![TypeId(19), TypeId(17)])),
                    node(19, TypeShape::Scalar(ScalarKind::Int32)),
                ],
                vec![
                    (bool_ty.clone(), TargetTypeRefV1::Graph(TypeId(17))),
                    (receiver, TargetTypeRefV1::Graph(TypeId(18))),
                    (i32.clone(), TargetTypeRefV1::Graph(TypeId(19))),
                ],
                vec![
                    (
                        ScalarKind::Bool,
                        symbol("Bool", DeclarationKind::BuiltinType),
                    ),
                    (
                        ScalarKind::Int32,
                        symbol("Int32", DeclarationKind::BuiltinType),
                    ),
                ],
                vec![],
            )
        }
        SyntaxRuleV1::FormatInterpolate => {
            signature.parameters = vec![parameter(i32.clone(), 0)];
            signature.returns = named(
                result.clone(),
                vec![
                    DeclArgument::Type(string.clone()),
                    DeclArgument::Type(named(size_error.clone(), vec![])),
                ],
            );
            request.module_names = vec![ModuleName {
                module: size_error.module.clone(),
                target: vec!["fixture".into()],
            }];
            (
                vec![],
                FiniteCallV1::Format(FormatIdentityV1 {
                    segments: vec![
                        FormatSegmentV1::Literal("A ".into()),
                        FormatSegmentV1::Hole {
                            argument: 0,
                            spec: FormatSpec::Default,
                        },
                    ],
                    argument_count: 1,
                    referenced_arguments: vec![0],
                }),
                "FMT/interpolate",
                "FormatTemplateCall",
                vec![SyntaxRuleV1::FormatInterpolate],
                vec![
                    node(
                        17,
                        TypeShape::Result {
                            ok: TypeId(18),
                            error: TypeId(19),
                        },
                    ),
                    node(18, TypeShape::Scalar(ScalarKind::String)),
                    node(
                        19,
                        TypeShape::Enum {
                            identity: ConcreteTypeIdentity {
                                declaration: size_error.clone(),
                                type_arguments: vec![],
                                const_arguments: vec![],
                                argument_order: vec![],
                            },
                            cases: vec![EnumCase {
                                name: "Limit".into(),
                                wire_name: "limit".into(),
                                constructor_visibility: Visibility::Public,
                            }],
                        },
                    ),
                    node(20, TypeShape::Scalar(ScalarKind::Int32)),
                ],
                vec![
                    (
                        signature.returns.clone(),
                        TargetTypeRefV1::Graph(TypeId(17)),
                    ),
                    (i32.clone(), TargetTypeRefV1::Graph(TypeId(20))),
                ],
                vec![
                    (
                        ScalarKind::String,
                        symbol("String", DeclarationKind::BuiltinType),
                    ),
                    (
                        ScalarKind::Int32,
                        symbol("Int32", DeclarationKind::BuiltinType),
                    ),
                ],
                vec![(BindingConstructorKindV1::Result, result.clone())],
            )
        }
    };
    RuleData {
        signature,
        args,
        finite,
        leaf,
        production,
        allowed,
        nodes,
        maps,
        scalars,
        constructors,
    }
}
