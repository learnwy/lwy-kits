//! H support bodies cross the real public emitter and a fresh resource reader.
use super::*;
use crate::semantic::symbol::ArtifactFile;

struct Files(Vec<ArtifactFile>);
impl TargetArtifactBytesV1 for Files {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}

#[test]
fn public_package_retains_forward_library_support_after_input_owners_are_gone() {
    let mut packet = None;
    super::leaf::leaf_fixture(|request, options, validation| {
        let mut inputs = options.bound.resource_inputs.clone();
        let mut reference = |name: &str| {
            let mut symbol = frame();
            symbol.kind = DeclarationKind::Alias;
            symbol.declaration_path = vec![name.into()];
            inputs.declarations.push(DeclarationBindingV1 {
                symbol: symbol.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
            TargetTypeRefV1::Library {
                declaration: symbol,
                arguments: vec![],
            }
        };
        let presence = reference("OptionalFlag");
        let list = reference("FlagList");
        let result = reference("FlagResult");
        let tuple = reference("FlagTuple");
        let array = reference("FlagArray");
        drop(reference);
        let flag = TargetTypeRefV1::Graph(TypeId(17));
        // The first body refers forward to the second. These are independently
        // carried concrete bodies; no graph TypeId is invented for either one.
        for (reference, shape) in [
            (list.clone(), SupportTypeShapeV1::List(presence.clone())),
            (presence.clone(), SupportTypeShapeV1::Presence(flag.clone())),
            (
                result.clone(),
                SupportTypeShapeV1::Result {
                    ok: list.clone(),
                    error: flag.clone(),
                },
            ),
            (
                tuple.clone(),
                SupportTypeShapeV1::Tuple(vec![list.clone(), result.clone()]),
            ),
            (
                array.clone(),
                SupportTypeShapeV1::Array {
                    element: presence.clone(),
                    length: 0,
                },
            ),
        ] {
            inputs.support_types.push(SupportTypeDefinitionV1 {
                reference,
                origin: OriginId(1),
                derives: vec![],
                shape,
            });
        }
        // A transparent Bool alias carries the support closure in its concrete
        // arguments. This makes every support body reachable from the actual
        // Eq result API, without changing its native Boolean representation.
        let mut alias = frame();
        alias.kind = DeclarationKind::Alias;
        alias.declaration_path = vec!["FlagWithSupport".into()];
        let arguments = vec![presence.clone(), list.clone(), result.clone(), tuple, array];
        let alias_reference = TargetTypeRefV1::Library {
            declaration: alias.clone(),
            arguments: arguments.clone(),
        };
        inputs.declarations.push(DeclarationBindingV1 {
            symbol: alias,
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: ["A", "B", "C", "D", "E"]
                    .into_iter()
                    .map(|name| TypeParameterDecl {
                        name: name.into(),
                        bounds: vec![],
                    })
                    .collect(),
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        });
        inputs.support_types.push(SupportTypeDefinitionV1 {
            reference: alias_reference.clone(),
            origin: OriginId(1),
            derives: vec![],
            shape: SupportTypeShapeV1::Scalar(ScalarKind::Bool),
        });
        let GeneratedBodySignatureV1::TypeOperation(original) =
            options.body.definitions[0].signature
        else {
            panic!("equality fixture");
        };
        let signature = ConcreteTargetSignatureV1 {
            returns: alias_reference.clone(),
            ..original.clone()
        };
        let return_representation = GeneratedBodyRepresentationInputV1 {
            value: GeneratedBodyValueV1::TypeReturn {
                r#type: &signature.returns,
                ownership: signature.return_ownership,
            },
            ..options.body.representations[1]
        };
        let positions = [
            options.body.representations[0],
            options.body.representations[0],
            return_representation,
        ];
        let wrapper = GeneratedBodyAdapterInputV1 {
            binding: options.body.wrappers[0].binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            representations: &positions,
        };
        let helper = GeneratedBodyAdapterInputV1 {
            binding: options.body.helpers[0].binding,
            ..wrapper
        };
        let wrappers = [wrapper];
        let helpers = [helper];
        let representations = [options.body.representations[0], return_representation];
        let definitions = [GeneratedBodyDefinitionV1 {
            signature: GeneratedBodySignatureV1::TypeOperation(&signature),
            wrapper,
            helpers: &helpers,
            ..options.body.definitions[0]
        }];
        let bound = TargetBoundRenderOptionsV1 {
            internal_hasher: None,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: &inputs,
            binding_input: TargetBindingRenderInputV1 {
                plan: options.bound.binding_input.plan,
                facts: options.bound.binding_input.facts,
                artifact_path: options.bound.binding_input.artifact_path,
            },
        };
        let body = GeneratedBodyPreInputsV1 {
            definitions: &definitions,
            wrappers: &wrappers,
            helpers: &helpers,
            representations: &representations,
            contracts: &request.helper_contracts,
            ..*options.body
        };
        let generated = TargetGeneratedBoundRenderOptionsV1 {
            bound: &bound,
            body: &body,
        };
        let output = render_typescript_generated_bound_v1(request, &generated, validation).unwrap();
        assert!(output.types().api.operations.iter().any(|operation| {
            operation.type_id == TypeId(17) && operation.role == ValueOperationRoleV1::Equal
        }));
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_SUPPORT_PATH") {
            let destination = std::path::PathBuf::from(destination);
            for file in &output.types().rendered.files {
                let path = destination.join(&file.path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, &file.bytes).unwrap();
            }
        }
        let resource = output
            .types()
            .rendered
            .files
            .iter()
            .find(|file| file.path == "lwy.target-type-resource.v1.json")
            .unwrap();
        let admission = TargetResourceAdmissionV1 {
            expected_binding: output.binding().clone(),
            resource: ArtifactRefV1 {
                path: resource.path.clone(),
                kind: resource.kind,
                media_type: resource.media_type.clone(),
                bytes: resource.bytes.len() as u64,
                content: resource.content.clone(),
                origin_ids: resource.origin_ids.clone(),
            },
            limits: request.limits.clone(),
        };
        packet = Some((
            Files(output.types().rendered.files.clone()),
            admission,
            presence,
            list,
            result,
        ));
    });
    // The original request, prepared view, emitter API and supplied bodies have
    // all been dropped. Only the actual returned files and trusted tuple remain.
    let (files, admission, presence, list, result) = packet.unwrap();
    let bytes = files.get(&admission.resource.path).unwrap();
    let reader = read_target_type_resource_v1(bytes, &admission, &files).unwrap();
    let presence = reader.resolve(&presence).unwrap();
    let list = reader.resolve(&list).unwrap();
    assert!(matches!(&reader.definition(list).unwrap().body,
        DefinitionBodyV1::LibraryInstance { shape: ResourceTypeShapeV1::List(child), .. } if *child == presence
    ));
    assert!(
        matches!(&reader.definition(reader.resolve(&result).unwrap()).unwrap().body,
            DefinitionBodyV1::LibraryInstance { shape: ResourceTypeShapeV1::Result { ok, .. }, .. } if *ok == list
        )
    );
}
