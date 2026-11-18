//! Same spelling and matching candidate tables do not change original nominal ownership.
use super::*;
fn with_inputs(
    options: &TargetGeneratedBoundRenderOptionsV1<'_>,
    inputs: &TargetResourceInputsV1,
    run: impl FnOnce(&TargetGeneratedBoundRenderOptionsV1<'_>),
) {
    let bound = TargetBoundRenderOptionsV1 {
        internal_hasher: options.bound.internal_hasher,
        resource_inputs: inputs,
        binding_input: TargetBindingRenderInputV1 {
            facts: options.bound.binding_input.facts,
            plan: options.bound.binding_input.plan,
            artifact_path: options.bound.binding_input.artifact_path,
        },
        ..*options.bound
    };
    run(&TargetGeneratedBoundRenderOptionsV1 {
        bound: &bound,
        body: options.body,
    });
}
#[test]
fn compare_rejects_same_spelled_foreign_order_even_with_its_real_admitted_body() {
    crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
        |request, options, validation| {
            let mut inputs = options.bound.resource_inputs.clone();
            let mut foreign = inputs.support_types[0].clone();
            let TargetTypeRefV1::Library { declaration, .. } = &mut foreign.reference else {
                panic!("nominal Order")
            };
            declaration.module.package.source = Digest("9".repeat(64));
            let symbol = declaration.clone();
            let SupportTypeShapeV1::Enum { identity, .. } = &mut foreign.shape else {
                panic!("enum Order")
            };
            identity.declaration = symbol.clone();
            let reference = foreign.reference.clone();
            inputs.declarations.push(DeclarationBindingV1 {
                symbol,
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
            inputs.support_types.push(foreign);
            with_inputs(options, &inputs, |options| {
                negative::changed_signature(
                    options,
                    ValueOperationRoleV1::Compare,
                    |s| s.returns = reference,
                    |wrong| {
                        let error =
                            render_typescript_generated_bound_v1(request, wrong, validation)
                                .err()
                                .unwrap();
                        assert_eq!(error.code, RenderRejectCode::ContractMismatch);
                        assert_eq!(error.issue, ValidationIssue::Symbol);
                    },
                )
            });
        },
    );
}
#[test]
fn debug_rejects_wrong_limit_field_order_and_integer_width() {
    for order in [false, true] {
        crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
            |request, options, validation| {
                let mut inputs = options.bound.resource_inputs.clone();
                let bytes = inputs.support_types[6].reference.clone();
                let SupportTypeShapeV1::Record { fields, .. } = &mut inputs.support_types[1].shape
                else {
                    panic!("DebugLimits")
                };
                if order {
                    fields.swap(0, 1);
                } else {
                    fields[0].ty = bytes;
                }
                with_inputs(options, &inputs, |wrong| {
                    let error = render_typescript_generated_bound_v1(request, wrong, validation)
                        .err()
                        .unwrap();
                    assert_eq!(error.code, RenderRejectCode::ContractMismatch);
                    assert_eq!(error.issue, ValidationIssue::Symbol);
                });
            },
        );
    }
}

#[test]
fn native_function_cannot_be_relabelled_as_a_static_function_in_every_selected_table() {
    crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
        |request, options, validation| {
            let mut binding = options.body.helpers[0].binding.clone();
            binding.target.kind = TargetSymbolKindV1::StaticFunction;
            let mut structural = options.bound.structural.clone();
            let selected = structural
                .bindings
                .iter_mut()
                .find(|b| b.symbol_id == binding.symbol_id)
                .unwrap();
            *selected = binding.clone();
            let facts = TargetBindingPreInputsV1 {
                package: &structural.package,
                ..*options.bound.binding_input.facts
            };
            let bound = TargetBoundRenderOptionsV1 {
                internal_hasher: options.bound.internal_hasher,
                structural: &structural,
                binding_input: TargetBindingRenderInputV1 {
                    facts: &facts,
                    plan: options.bound.binding_input.plan,
                    artifact_path: options.bound.binding_input.artifact_path,
                },
                ..*options.bound
            };
            let helper = GeneratedBodyAdapterInputV1 {
                binding: &binding,
                ..options.body.helpers[0]
            };
            let helper_list = [helper];
            let helpers = [helper, options.body.helpers[1]];
            let definitions = [
                GeneratedBodyDefinitionV1 {
                    helpers: &helper_list,
                    ..options.body.definitions[0]
                },
                options.body.definitions[1],
            ];
            let body = GeneratedBodyPreInputsV1 {
                helpers: &helpers,
                definitions: &definitions,
                ..*options.body
            };
            let error = render_typescript_generated_bound_v1(
                request,
                &TargetGeneratedBoundRenderOptionsV1 {
                    bound: &bound,
                    body: &body,
                },
                validation,
            )
            .err()
            .unwrap();
            assert_eq!(error.code, RenderRejectCode::ContractMismatch);
            assert_eq!(error.issue, ValidationIssue::Symbol);
        },
    );
}
