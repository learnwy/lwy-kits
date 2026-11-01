//! Real public generated routes retain every ordinary builtin case and release.
use super::*;
#[test]
fn public_ordinary_sum_cases_and_release_have_actual_body_links() {
    for kind in [
        BindingConstructorKindV1::Option,
        BindingConstructorKindV1::Nullable,
        BindingConstructorKindV1::Presence,
        BindingConstructorKindV1::Result,
        BindingConstructorKindV1::Outcome,
    ] {
        super::sum_fixture::with_sum(kind, |request, options, validation| {
            let output =
                render_typescript_generated_bound_v1(request, options, validation).unwrap();
            for expected in options.body.definitions {
                let GeneratedBodyEntryV1::TypeOperation {
                    type_id,
                    role,
                    member,
                } = expected.entry
                else {
                    panic!("sum operation");
                };
                assert!(
                    output
                        .types()
                        .api
                        .operations
                        .iter()
                        .any(|operation| operation.type_id == type_id
                            && operation.role == role
                            && operation.member.as_deref() == member)
                );
            }
            assert!(
                output
                    .body_links()
                    .iter()
                    .flat_map(|link| link.entries())
                    .all(
                        |entry| entry.implementation().span.start < entry.implementation().span.end
                    )
            );
            if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_SUM_PATH") {
                let destination =
                    std::path::PathBuf::from(destination).join(format!("{kind:?}").to_lowercase());
                for file in &output.types().rendered.files {
                    let path = destination.join(&file.path);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, &file.bytes).unwrap();
                }
            }
        });
    }
}

#[test]
fn a_builtin_case_cannot_disappear_from_both_expected_and_emitted_operations() {
    super::sum_fixture::with_sum(
        BindingConstructorKindV1::Presence,
        |request, options, validation| {
            let definitions: Vec<_> = options
                .body
                .definitions
                .iter()
                .copied()
                .filter(|definition| {
                    !matches!(
                        definition.entry,
                        GeneratedBodyEntryV1::TypeOperation {
                            role: ValueOperationRoleV1::CaseMake,
                            member: Some("present"),
                            ..
                        }
                    )
                })
                .collect();
            let body = GeneratedBodyPreInputsV1 {
                definitions: &definitions,
                ..*options.body
            };
            let Err(error) = render_typescript_generated_bound_v1(
                request,
                &TargetGeneratedBoundRenderOptionsV1 {
                    bound: options.bound,
                    body: &body,
                },
                validation,
            ) else {
                panic!("missing present constructor was admitted");
            };
            assert_eq!(error.code, RenderRejectCode::GraphInvalid);
            assert!(error.diagnostics.iter().any(|diagnostic| diagnostic.code
                == "render.typescript.required_operation"
                && diagnostic.origin == Some(OriginId(1))));
        },
    );
}
