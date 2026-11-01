//! Synthetic H inputs exercise real emitted native adapters, never Source qualification.
use super::*;
mod fixture;
mod project_fixture;
mod negative;
mod ordinary;
mod identities;

#[test]
fn public_native_order_and_debug_keep_source_results_and_actual_body_links() {
    fixture::run(|request, options, validation| {
        let result = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        for expected in options.body.definitions {
            let GeneratedBodyEntryV1::TypeOperation { role, .. } = expected.entry else {
                panic!("native type operation")
            };
            let operation = result
                .types()
                .api
                .operations
                .iter()
                .find(|o| o.role == role)
                .unwrap();
            let GeneratedBodySignatureV1::TypeOperation(signature) = expected.signature else {
                panic!("type signature")
            };
            assert_eq!(&operation.signature, signature);
        }
        let source = result
            .types()
            .rendered
            .files
            .iter()
            .find(|f| f.path == "generated.ts")
            .unwrap();
        let source = std::str::from_utf8(&source.bytes).unwrap();
        assert!(source.contains("binder.sourceOrder("));
        assert!(source.contains("sourceOrder.value.compare("));
        assert!(source.contains("binder.sourceDebug({limits:"));
        assert!(source.contains("sourceDebug.value.debug("));
        for entry in result.body_links().iter().flat_map(|l| l.entries()) {
            let span = &entry.implementation().span;
            assert!(source[span.start as usize..span.end as usize].contains("return invoke(c,"));
        }
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_NATIVE_SUPPORT_PATH") {
            for file in &result.types().rendered.files {
                let path = std::path::PathBuf::from(&destination).join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}

#[test]
fn consistently_claimed_boolean_compare_result_cannot_redefine_native_abi() {
    fixture::run(|request, options, validation| {
        let original = options
            .body
            .definitions
            .iter()
            .find(|d| {
                matches!(
                    d.entry,
                    GeneratedBodyEntryV1::TypeOperation {
                        role: ValueOperationRoleV1::Compare,
                        ..
                    }
                )
            })
            .unwrap();
        let GeneratedBodySignatureV1::TypeOperation(signature) = original.signature else {
            panic!("type signature")
        };
        let mut wrong = signature.clone();
        wrong.returns = TargetTypeRefV1::Graph(TypeId(17));
        let ret = GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &wrong.returns,
                ownership: wrong.return_ownership,
            },
            ..options.body.representations[0]
        };
        let positions = [
            options.body.representations[0],
            options.body.representations[0],
            ret,
        ];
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
        let helpers = [helper];
        let definitions = [
            GeneratedBodyDefinitionV1 {
                signature: GeneratedBodySignatureV1::TypeOperation(&wrong),
                wrapper,
                helpers: &helpers,
                ..*original
            },
            options.body.definitions[1],
        ];
        let wrappers = [wrapper, options.body.wrappers[1]];
        let all_helpers = [helper, options.body.helpers[1]];
        let representations = [
            options.body.representations[0],
            ret,
            options.body.representations[2],
            options.body.representations[3],
        ];
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &all_helpers,
            representations: &representations,
            ..*options.body
        };
        let wrong = TargetGeneratedBoundRenderOptionsV1 {
            bound: options.bound,
            body: &body,
        };
        assert!(matches!(
            render_typescript_generated_bound_v1(request, &wrong, validation),
            Err(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            })
        ));
    });
}

#[test]
fn public_native_projections_keep_distinct_result_only_views() {
    for kind in [
        BindingConstructorKindV1::Option,
        BindingConstructorKindV1::Nullable,
        BindingConstructorKindV1::Presence,
        BindingConstructorKindV1::Result,
    ] {
        project_fixture::with_project(kind, |request, options, validation| {
            let output =
                render_typescript_generated_bound_v1(request, options, validation).unwrap();
            let operation = output
                .types()
                .api
                .operations
                .iter()
                .find(|o| o.role == ValueOperationRoleV1::Project)
                .unwrap();
            assert!(matches!(
                operation.signature.returns,
                TargetTypeRefV1::Library { .. }
            ));
            let source = output
                .types()
                .rendered
                .files
                .iter()
                .find(|f| f.path == "lwy-types.ts")
                .unwrap();
            let text = std::str::from_utf8(&source.bytes).unwrap();
            assert!(text.contains(if kind == BindingConstructorKindV1::Result {
                "binder.hostResult("
            } else {
                "binder.optionalResult("
            }));
            if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_NATIVE_PROJECT_PATH") {
                for file in &output.types().rendered.files {
                    let path = std::path::PathBuf::from(&destination)
                        .join(format!("{kind:?}").to_lowercase())
                        .join(&file.path);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, &file.bytes).unwrap();
                }
            }
        });
    }
}

#[test]
fn public_nominal_tag_uses_the_actual_uint32_case_owner() {
    project_fixture::with_tag(|request, options, validation| {
        let output = render_typescript_generated_bound_v1(request, options, validation).unwrap();
        let source = output
            .types()
            .rendered
            .files
            .iter()
            .find(|f| f.path == "generated.ts")
            .unwrap();
        assert!(
            std::str::from_utf8(&source.bytes)
                .unwrap()
                .contains("binder.caseIndex(")
        );
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_NATIVE_TAG_PATH") {
            for file in &output.types().rendered.files {
                let path = std::path::PathBuf::from(&destination).join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
    });
}
