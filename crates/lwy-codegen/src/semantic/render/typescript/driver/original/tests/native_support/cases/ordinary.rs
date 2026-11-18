//! Ordinary and generated APIs consume one native member plan and real Library bodies.
use super::*;
#[test]
fn ordinary_native_members_keep_generated_signatures_and_nominal_library_declarations() {
    crate::semantic::render::typescript::driver::original::tests::native_support::fixtures::run(
        |request, options, validation| {
            let mut inputs = options.bound.resource_inputs.clone();
            let mut unit = frame();
            unit.kind = DeclarationKind::BuiltinType;
            unit.declaration_path = vec!["HReleaseUnit".into()];
            inputs.declarations.push(DeclarationBindingV1 {
                symbol: unit.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
            inputs.support_types.push(SupportTypeDefinitionV1 {
                reference: TargetTypeRefV1::Library {
                    declaration: unit,
                    arguments: vec![],
                },
                origin: OriginId(1),
                derives: vec![],
                shape: SupportTypeShapeV1::Scalar(ScalarKind::Unit),
            });
            let bound = TargetBoundRenderOptionsV1 {
                internal_hasher: options.bound.internal_hasher,
                resource_inputs: &inputs,
                binding_input: TargetBindingRenderInputV1 {
                    facts: options.bound.binding_input.facts,
                    plan: options.bound.binding_input.plan,
                    artifact_path: options.bound.binding_input.artifact_path,
                },
                ..*options.bound
            };
            let output =
                crate::semantic::render::typescript::driver::route::bound::render_typescript_bound_v1(
                    request, &bound, validation,
                )
                .unwrap();
            for expected in options.body.definitions {
                let GeneratedBodyEntryV1::TypeOperation { role, .. } = expected.entry else {
                    panic!("native type operation")
                };
                let GeneratedBodySignatureV1::TypeOperation(signature) = expected.signature else {
                    panic!("native signature")
                };
                let actual = output
                    .types()
                    .api
                    .operations
                    .iter()
                    .find(|op| op.role == role)
                    .unwrap();
                assert_eq!(&actual.signature, signature);
            }
            let support = output
                .types()
                .rendered
                .files
                .iter()
                .find(|f| f.path == "lwy-support.d.ts")
                .unwrap();
            let text = std::str::from_utf8(&support.bytes).unwrap();
            assert!(text.contains("export declare class LSupport_S0{private constructor();"));
            assert!(text.contains("export declare class LSupport_S1{private constructor();"));
            assert!(text.contains("LSupport_S5,LSupport_S6"));
            if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_NATIVE_ORDINARY_PATH") {
                for file in &output.types().rendered.files {
                    let path = std::path::PathBuf::from(&destination).join(&file.path);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, &file.bytes).unwrap();
                }
            }
        },
    );
}
