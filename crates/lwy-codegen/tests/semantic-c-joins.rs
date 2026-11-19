mod support;
#[path = "c-support/mod.rs"]
mod c_support;
use c_support::*;
use lwy_codegen::semantic::{
    graph::*, render::c::*, request::OperationRef, symbol::*, validate::*,
};
use support::*;
#[test]
fn contextual_affine_and_async_callable_consumers_have_distinct_public_port_joins() {
    for category in 0..4 {
        let mut call = callable();
        let mut nodes = vec![node(1, TypeShape::Scalar(ScalarKind::Unit))];
        match category {
            0 => call.effects.push(OperationRef {
                interface_id: "synthetic.host".into(),
                version: 1,
                operation: "read".into(),
            }),
            1 | 2 => {
                nodes.push(node(
                    2,
                    TypeShape::Resource(symbol("File", DeclarationKind::ResourceKind)),
                ));
                if category == 1 {
                    call.parameters.push(Parameter {
                        ty: TypeId(2),
                        ownership: Ownership::Borrow,
                    });
                } else {
                    call.returns = TypeId(2);
                    call.return_ownership = ReturnOwnership::Owned;
                }
            }
            _ => call.mode = CallMode::Async,
        }
        nodes.push(node(3, TypeShape::Callable(call)));
        let r = admitted(request(nodes, 3));
        validate_request(&r).unwrap();
        assert_eq!(
            render_c(&r, &options()).unwrap_err().code,
            RenderRejectCode::MissingHelper
        );
    }
}
#[test]
fn each_trusted_opaque_role_retains_its_exact_admission_and_missing_layout_join() {
    for (name, role, arity) in [
        ("Effect", OpaqueRole::Effect, 1),
        ("Transition", OpaqueRole::Transition, 2),
        ("Slot", OpaqueRole::Slot, 1),
        ("View", OpaqueRole::View, 1),
        ("EventBinding", OpaqueRole::EventBinding, 1),
    ] {
        let declaration = symbol(name, DeclarationKind::Library);
        let representation = Revision {
            component: format!("synthetic.{name}.layout"),
            ..revision()
        };
        let identity = ConcreteTypeIdentity {
            declaration: declaration.clone(),
            type_arguments: vec![TypeId(1); arity],
            const_arguments: vec![],
            argument_order: vec![NominalArgumentV1::Type; arity],
        };
        let r = admitted(request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Unit)),
                node(
                    2,
                    TypeShape::LibraryOpaque {
                        identity,
                        role,
                        arguments: vec![TypeId(1); arity],
                        representation_contract: representation.clone(),
                    },
                ),
            ],
            2,
        ));
        let context = RenderValidationContext {
            semantics: revision(),
            opaque_declarations: vec![OpaqueDeclaration {
                declaration,
                role,
                type_arity: arity,
                const_arity: 0,
                representation_contract: representation,
            }],
        };
        validate_request_with_context(&r, &context).unwrap();
        assert_eq!(
            render_c_with_context(&r, &options(), &context)
                .unwrap_err()
                .code,
            RenderRejectCode::MissingHelper
        );
    }
}

#[test]
fn affine_guards_and_nested_envelopes_have_distinct_layouts_without_ordinary_clone() {
    let r = admitted(request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Unit)),
            node(
                2,
                TypeShape::Resource(symbol("File", DeclarationKind::ResourceKind)),
            ),
            node(
                3,
                TypeShape::Task {
                    success: TypeId(1),
                    error: TypeId(1),
                },
            ),
            node(
                4,
                TypeShape::Stream {
                    element: TypeId(1),
                    error: TypeId(1),
                },
            ),
            node(
                5,
                TypeShape::RuntimeToken {
                    kind: RuntimeTokenKind::Scope,
                    resource: None,
                },
            ),
            node(6, TypeShape::Option(TypeId(2))),
            node(
                7,
                TypeShape::Result {
                    ok: TypeId(6),
                    error: TypeId(1),
                },
            ),
            node(
                8,
                TypeShape::Outcome {
                    success: TypeId(7),
                    error: TypeId(1),
                },
            ),
        ],
        8,
    ));
    let rendered = render_c(&r, &options()).unwrap();
    let api = c_module_api(&rendered).unwrap();
    for id in 2..=8 {
        assert!(
            rendered
                .symbols
                .iter()
                .any(|s| s.key.ty == TypeId(id) && s.key.role == SymbolRole::Type)
        );
        assert!(!rendered.symbols.iter().any(|s| s.key.ty == TypeId(id)
            && matches!(s.key.role, SymbolRole::Clone | SymbolRole::Release)));
        assert!(!api.value_types.iter().any(|t| t.ty == id));
    }
}

#[test]
fn grant_and_borrow_tokens_need_context_owned_projection_without_leaf_storage() {
    for kind in [RuntimeTokenKind::Grant, RuntimeTokenKind::Borrow] {
        let r = admitted(request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Unit)),
                node(
                    2,
                    TypeShape::Resource(symbol("File", DeclarationKind::ResourceKind)),
                ),
                node(
                    3,
                    TypeShape::RuntimeToken {
                        kind,
                        resource: if kind == RuntimeTokenKind::Borrow {
                            Some(TypeId(2))
                        } else {
                            None
                        },
                    },
                ),
            ],
            3,
        ));
        validate_request(&r).unwrap();
        assert_eq!(
            render_c(&r, &options()).unwrap_err().code,
            RenderRejectCode::MissingHelper
        );
    }
}
