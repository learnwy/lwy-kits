//! Original controlled-source/bound callers use real emission and shared finalization.
use super::original_fixture::{Placement, fixture};
use crate::semantic::render::typescript::driver::route::{bound, source};
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_binding_plan::*, target_resource::*,
    target_types::*, validate::*,
};

struct Files<'a>(&'a [ArtifactFile]);
impl TargetArtifactBytesV1 for Files<'_> {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}

#[test]
fn original_controlled_source_package_keeps_requested_api_and_real_resource() {
    fixture(
        Placement::SameModule,
        |request, _, options, validation, _| {
            let output =
                source::render_typescript_source_types_v1(request, options, validation).unwrap();
            let actual = output.read(&options.control).unwrap();
            assert!(
                actual
                    .api
                    .operations
                    .iter()
                    .any(|operation| operation.type_id == TypeId(17)
                        && operation.role == ValueOperationRoleV1::Equal)
            );
            assert!(
                actual
                    .api
                    .operations
                    .iter()
                    .any(|operation| operation.type_id == TypeId(18)
                        && operation.role == ValueOperationRoleV1::Make)
            );
            assert!(
                actual
                    .rendered
                    .files
                    .iter()
                    .any(|file| file.path == "lwy.target-type-resource.v1.json")
            );
            emit(actual, "source", None);
        },
    );
}

#[test]
fn original_bound_package_joins_independent_roles_and_retains_original_work() {
    for placement in [Placement::SameModule, Placement::SeparateModule] {
        fixture(placement, |request, options, source, validation, owner| {
            owner.unit().unwrap();
            let before = owner.performed();
            let source_options = SourceTargetBoundRenderOptionsV1 {
                source,
                binding_input: TargetBindingRenderInputV1 {
                    plan: options.binding_input.plan,
                    facts: options.binding_input.facts,
                    artifact_path: options.binding_input.artifact_path,
                },
            };
            let output = bound::render_typescript_source_types_bound_with_work_v1(
                request,
                &source_options,
                validation,
                owner,
            )
            .unwrap();
            assert!(owner.performed() > before);
            let actual = output.read(&source.control).unwrap();
            assert!(actual.body_links().is_empty());
            let role = &actual.plan().instances[0].roles[0];
            assert_eq!(role.role, BindingRoleKindV1::Call);
            assert_eq!(
                role.signature.parameters,
                [BindingParameterV1::Source {
                    r#type: TargetTypeRefV1::Graph(TypeId(17)),
                    ownership: Ownership::Value
                }]
            );
            assert_eq!(
                role.signature.returns,
                BindingReturnV1::Call {
                    result: TargetTypeRefV1::Graph(TypeId(17)),
                    ownership: ReturnOwnership::Value
                }
            );
            observe_actual_span(request, actual, role, owner);
            emit(
                actual.types(),
                match placement {
                    Placement::SameModule => "same",
                    Placement::SeparateModule => "separate",
                },
                Some(&role.target),
            );
        });
    }
}

#[test]
fn original_bound_with_work_rejects_a_copied_control_object() {
    fixture(
        Placement::SameModule,
        |request, options, source, validation, owner| {
            let copied = SourceTargetRenderOptionsV1 {
                internal_hasher: source.internal_hasher,
                structural: source.structural,
                binding: source.binding,
                resource_inputs: source.resource_inputs,
                control: source.control,
            };
            let wrong = SourceTargetBoundRenderOptionsV1 {
                source: &copied,
                binding_input: TargetBindingRenderInputV1 {
                    plan: options.binding_input.plan,
                    facts: options.binding_input.facts,
                    artifact_path: options.binding_input.artifact_path,
                },
            };
            assert!(
                matches!(bound::render_typescript_source_types_bound_with_work_v1(request, &wrong, validation, owner), Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::ContractMismatch)
            );
        },
    );
}

fn observe_actual_span(
    request: &TypeEmissionRequest,
    output: &TargetBoundTypesV1,
    role: &BindingRoleV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) {
    let types = output.types();
    let file = types
        .rendered
        .files
        .iter()
        .find(|file| file.path == "lwy.target-type-resource.v1.json")
        .unwrap();
    let resource = read_target_type_resource_v1(
        &file.bytes,
        &TargetResourceAdmissionV1 {
            expected_binding: output.binding().clone(),
            resource: ArtifactRefV1 {
                path: file.path.clone(),
                kind: file.kind,
                media_type: file.media_type.clone(),
                bytes: file.bytes.len() as u64,
                content: file.content.clone(),
                origin_ids: file.origin_ids.clone(),
            },
            limits: request.limits.clone(),
        },
        &Files(&types.rendered.files),
    )
    .unwrap();
    let prefix = format!(
        "export declare function {}(c:LwyContext,p0:LType_S0)",
        role.target.name
    );
    let (mapping, artifact, declaration) = resource
        .admitted_data()
        .origins
        .mappings
        .iter()
        .filter(|mapping| mapping.role == MappingRole::Declaration)
        .find_map(|mapping| {
            let artifact = types
                .rendered
                .files
                .iter()
                .find(|file| file.path == mapping.artifact)?;
            let bytes = artifact
                .bytes
                .get(mapping.generated.start as usize..mapping.generated.end as usize)?;
            let declaration = std::str::from_utf8(bytes).ok()?;
            declaration
                .starts_with(&prefix)
                .then_some((mapping, artifact, declaration))
        })
        .unwrap();
    assert!(
        resource
            .admitted_data()
            .symbol_bindings
            .iter()
            .all(|binding| binding.target.module != role.target.module
                || binding.target.name != role.target.name)
    );
    assert_eq!(mapping.origins, [OriginId(1)]);
    assert_eq!(artifact.content, owner.digest(&artifact.bytes).unwrap());
    assert!(declaration.ends_with(":LwyCall<LType_S0>;\n"));
    assert_eq!(mapping.artifact_content, artifact.content);
}

fn emit(types: &TargetTypesV1, name: &str, role: Option<&TargetSymbol>) {
    if let Some(directory) = std::env::var_os("LWY_TASK55_EMIT_ORIGINAL_PACKAGE_PATH") {
        let directory = std::path::PathBuf::from(directory).join(name);
        for file in &types.rendered.files {
            let path = directory.join(&file.path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, &file.bytes).unwrap();
        }
        if let Some(role) = role {
            let consumer = format!(
                "import type {{ {} as Identity }} from 'synthetic/{}';\nimport type {{ LType_S0 }} from 'synthetic/types';\nimport type {{ CallContextV1 }} from '@learnwy/app-core/runtime';\nimport type {{ Call }} from '@learnwy/app-core/values';\ntype Same<A,B>=[A] extends [B]?([B] extends [A]?true:false):false;\ntype Assert<T extends true>=T;\nconst input:Assert<Same<Parameters<typeof Identity>,[CallContextV1,LType_S0]>>=true;\nconst output:Assert<Same<ReturnType<typeof Identity>,Call<LType_S0>>>=true;\nconst value:LType_S0=true;\nif(!input||!output||!value)throw new Error('original binding ABI');\n",
                role.name,
                role.module.join("/")
            );
            std::fs::write(directory.with_extension("consumer.ts"), consumer).unwrap();
        }
    }
}
