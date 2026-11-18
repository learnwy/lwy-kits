//! Consistent candidate metadata cannot replace the independently selected native ABI.
use super::*;
pub(super) fn changed_signature(
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
    role: ValueOperationRoleV1,
    change: impl FnOnce(&mut ConcreteTargetSignatureV1),
    run: impl FnOnce(&TargetGeneratedBoundRenderOptionsV1<'_>),
) {
    let index = options
        .body
        .definitions
        .iter()
        .position(|d| matches!(d.entry,GeneratedBodyEntryV1::TypeOperation{role:r,..} if r==role))
        .unwrap();
    let original = options.body.definitions[index];
    let GeneratedBodySignatureV1::TypeOperation(signature) = original.signature else {
        panic!("type signature")
    };
    let mut wrong = signature.clone();
    change(&mut wrong);
    let positions: Vec<_> = original
        .wrapper
        .representations
        .iter()
        .enumerate()
        .map(|(index, p)| GeneratedBodyRepresentationInputV1 {
            value: if let Some(parameter) = wrong.parameters.get(index) {
                GeneratedBodyValueV1::TypeParameter(parameter)
            } else {
                GeneratedBodyValueV1::TypeReturn {
                    r#type: &wrong.returns,
                    ownership: wrong.return_ownership,
                }
            },
            ..*p
        })
        .collect();
    let wrapper = GeneratedBodyAdapterInputV1 {
        signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
        representations: &positions,
        ..original.wrapper
    };
    let helper = GeneratedBodyAdapterInputV1 {
        signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
        representations: &positions,
        ..original.helpers[0]
    };
    let helper_list = [helper];
    let mut definitions = options.body.definitions.to_vec();
    definitions[index] = GeneratedBodyDefinitionV1 {
        signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
        wrapper,
        helpers: &helper_list,
        ..original
    };
    let mut wrappers = options.body.wrappers.to_vec();
    wrappers[index] = wrapper;
    let mut helpers = options.body.helpers.to_vec();
    helpers[index] = helper;
    let mut representations: Vec<GeneratedBodyRepresentationInputV1<'_>> = Vec::new();
    for wrapper in &wrappers {
        for representation in wrapper.representations {
            let mut seen = false;
            for prior in &representations {
                seen |= same_representation(*prior, *representation);
            }
            if !seen {
                representations.push(*representation);
            }
        }
    }
    let body = GeneratedBodyPreInputsV1 {
        definitions: &definitions,
        wrappers: &wrappers,
        helpers: &helpers,
        representations: &representations,
        ..*options.body
    };
    run(&TargetGeneratedBoundRenderOptionsV1 {
        bound: options.bound,
        body: &body,
    });
}
#[test]
fn compare_rejects_wrong_receiver_and_ownership_even_when_tables_agree() {
    for own in [false, true] {
        crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
            |request, options, validation| {
                changed_signature(
                    options,
                    ValueOperationRoleV1::Compare,
                    |s| {
                        if own {
                            s.parameters[0].ownership = Ownership::Own;
                        } else {
                            s.parameters[0].r#type = s.returns.clone();
                        }
                    },
                    |wrong| {
                        assert!(
                            render_typescript_generated_bound_v1(request, wrong, validation)
                                .is_err()
                        );
                    },
                );
            },
        );
    }
}
#[test]
fn debug_rejects_boolean_limits_and_boolean_result_before_publication() {
    for result in [false, true] {
        crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
            |request, options, validation| {
                changed_signature(
                    options,
                    ValueOperationRoleV1::Debug,
                    |s| {
                        if result {
                            s.returns = TargetTypeRefV1::Graph(TypeId(17));
                        } else {
                            s.parameters[1].r#type = TargetTypeRefV1::Graph(TypeId(17));
                        }
                    },
                    |wrong| {
                        assert!(
                            render_typescript_generated_bound_v1(request, wrong, validation)
                                .is_err()
                        );
                    },
                );
            },
        );
    }
}
#[test]
fn native_project_rejects_source_storage_as_native_view_and_native_argument_ingress() {
    for ingress in [false, true] {
        crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::with_project(
            BindingConstructorKindV1::Option,
            |request, options, validation| {
                changed_signature(
                    options,
                    ValueOperationRoleV1::Project,
                    |s| {
                        if ingress {
                            s.parameters[0].r#type = s.returns.clone();
                        } else {
                            s.returns = s.parameters[0].r#type.clone();
                        }
                    },
                    |wrong| {
                        assert!(
                            render_typescript_generated_bound_v1(request, wrong, validation)
                                .is_err()
                        );
                    },
                );
            },
        );
    }
}
#[test]
fn compare_rejects_a_different_positional_representation_issuer() {
    crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
        |request, options, validation| {
            let original = options.body.definitions[0];
            let mut positions = original.wrapper.representations.to_vec();
            positions[2] = GeneratedBodyRepresentationInputV1 {
                binding: positions[0].binding,
                revision: positions[0].revision,
                ..positions[2]
            };
            let wrapper = GeneratedBodyAdapterInputV1 {
                representations: &positions,
                ..original.wrapper
            };
            let helper = GeneratedBodyAdapterInputV1 {
                representations: &positions,
                ..original.helpers[0]
            };
            let helper_list = [helper];
            let definitions = [
                GeneratedBodyDefinitionV1 {
                    wrapper,
                    helpers: &helper_list,
                    ..original
                },
                options.body.definitions[1],
            ];
            let wrappers = [wrapper, options.body.wrappers[1]];
            let helpers = [helper, options.body.helpers[1]];
            let mut representations = options.body.representations.to_vec();
            representations.push(positions[2]);
            let body = GeneratedBodyPreInputsV1 {
                definitions: &definitions,
                wrappers: &wrappers,
                helpers: &helpers,
                representations: &representations,
                ..*options.body
            };
            assert!(
                render_typescript_generated_bound_v1(
                    request,
                    &TargetGeneratedBoundRenderOptionsV1 {
                        bound: options.bound,
                        body: &body
                    },
                    validation
                )
                .is_err()
            );
        },
    );
}

#[test]
fn nominal_tag_rejects_a_boolean_result_even_with_consistent_tables() {
    crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::with_tag(
        |request, options, validation| {
            changed_signature(
                options,
                ValueOperationRoleV1::Project,
                |s| s.returns = TargetTypeRefV1::Graph(TypeId(17)),
                |wrong| {
                    assert!(
                        render_typescript_generated_bound_v1(request, wrong, validation).is_err()
                    );
                },
            );
        },
    );
}

fn same_representation(
    a: GeneratedBodyRepresentationInputV1<'_>,
    b: GeneratedBodyRepresentationInputV1<'_>,
) -> bool {
    a.binding == b.binding
        && a.revision == b.revision
        && match (a.value, b.value) {
            (GeneratedBodyValueV1::TypeParameter(a), GeneratedBodyValueV1::TypeParameter(b)) => {
                a == b
            }
            (
                GeneratedBodyValueV1::TypeReturn {
                    r#type: a,
                    ownership: ao,
                },
                GeneratedBodyValueV1::TypeReturn {
                    r#type: b,
                    ownership: bo,
                },
            ) => a == b && ao == bo,
            _ => false,
        }
}
