#![allow(dead_code)]
#[path = "portable_range.rs"]
mod portable_range;
// Different integration targets consume different fixture families.
#[allow(unused_imports)]
pub use portable_range::*;
mod range;
use lwy_codegen::semantic::{graph::*, request::*, symbol::*, target_resource::*, target_types::*};
pub use range::*;
use sha2::{Digest as _, Sha256};
pub fn digest(bytes: &[u8]) -> Digest {
    Digest(format!("{:x}", Sha256::digest(bytes)))
}
pub fn revision(component: &str) -> Revision {
    Revision {
        component: component.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(component.as_bytes()),
    }
}
pub fn package() -> PackageInstanceId {
    PackageInstanceId {
        name: "fixture".into(),
        version: SemVersion {
            major: 1,
            minor: 0,
            patch: 0,
            prerelease: None,
            build: None,
        },
        source: digest(b"structural fixture"),
    }
}
pub fn symbol(name: &str, kind: DeclarationKind) -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: package(),
            path: vec!["fixture".into()],
        },
        declaration_path: vec![name.into()],
        kind,
        occurrence: None,
    }
}
pub fn binding() -> TargetRequestBindingV1 {
    TargetRequestBindingV1 {
        request: RequestInstanceV1 {
            authority: "fixture".into(),
            instance: "00112233445566778899aabbccddeeff".into(),
            generation: 1,
        },
        compiler: revision("compiler"),
        design_contract: revision("design"),
        projection_contract: revision("projection"),
        semantics: revision("semantics"),
        profile: revision("profile"),
        inputs: vec![],
    }
}
pub fn fixture(
    editor_version: Option<i32>,
) -> (
    TypeEmissionRequest,
    TargetTypesV1,
    TargetResourceProjectionV1,
) {
    let origins = OriginTable {
        schema: "lwy.origins".into(),
        major: 1,
        minor: 0,
        snapshot: digest(b"source snapshot"),
        entries: vec![OriginEntry {
            id: OriginId(1),
            source: Some(SourceOrigin {
                file: FileId {
                    package: package(),
                    path: "fixture.lwy".into(),
                },
                revision: SourceRevision {
                    content: digest(b"false"),
                    host_sequence: 1,
                    editor_version,
                },
                range: ByteRange { start: 0, end: 5 },
            }),
            parents: vec![],
            transform: OriginTransform::Source,
            symbol: None,
            instance: None,
            helper: None,
        }],
        mappings: vec![],
    };
    let request = TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision("semantics"),
            nodes: vec![TypeNode {
                id: TypeId(17),
                origin: OriginId(1),
                shape: TypeShape::Scalar(ScalarKind::Bool),
                derives: vec![],
            }],
            roots: vec![TypeId(17)],
            aliases: vec![],
        },
        dialect: Dialect::TypeScript,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: origins.clone(),
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 10_000_000,
        },
    };
    let declaration = b"type Value = boolean;\n";
    let function = b"function makeValue(): Value { return false; }\n";
    let bytes = [declaration.as_slice(), function.as_slice()].concat();
    let value = EmittedSymbol {
        module: vec!["fixture".into()],
        name: "Value".into(),
        artifact: "fixture.ts".into(),
    };
    let make = EmittedSymbol {
        module: vec!["fixture".into()],
        name: "makeValue".into(),
        artifact: "fixture.ts".into(),
    };
    let types = TargetTypesV1 {
        rendered: RenderedTypes {
            files: vec![ArtifactFile {
                path: "fixture.ts".into(),
                kind: ArtifactKind::TargetSource,
                content: digest(&bytes),
                bytes,
                media_type: "text/typescript".into(),
                origin_ids: vec![OriginId(1)],
            }],
            symbols: vec![TypeSymbol {
                key: SymbolKey {
                    ty: TypeId(17),
                    role: SymbolRole::Type,
                    member: None,
                },
                target: value.clone(),
            }],
            alias_symbols: vec![],
            helper_requirements: vec![],
            origins,
        },
        api: TargetTypeApiV1 {
            schema: "lwy.target-type-api".into(),
            major: 1,
            minor: 0,
            dialect: Dialect::TypeScript,
            operations: vec![TypeOperationV1 {
                type_id: TypeId(17),
                role: ValueOperationRoleV1::Make,
                member: None,
                target: make.clone(),
                signature: ConcreteTargetSignatureV1 {
                    context: TargetContextV1::None,
                    parameters: vec![],
                    returns: TargetTypeRefV1::Graph(TypeId(17)),
                    return_ownership: ReturnOwnership::Value,
                    convention: TargetConventionV1::Leaf,
                },
                visibility: TargetVisibilityV1::Public,
                ownership: vec![],
                return_ownership: ReturnOwnership::Value,
            }],
            frames: vec![],
            requirements: vec![],
        },
    };
    let projection = TargetResourceProjectionV1 {
        binding: binding(),
        declarations: vec![],
        definitions: vec![DefinitionV1 {
            id: DefinitionIdV1(0),
            body: DefinitionBodyV1::RequestNode {
                type_id: TypeId(17),
            },
        }],
        type_map: vec![TypeMapEntryV1 {
            type_id: TypeId(17),
            definition: DefinitionIdV1(0),
        }],
        layouts: vec![],
        operation_links: vec![OperationLinkV1 {
            operation: 0,
            definition: DefinitionIdV1(0),
            codec_identity: None,
            symbol: 1,
        }],
        symbol_bindings: vec![
            SymbolBindingV1 {
                target: value,
                declaration_start: 0,
                declaration_end: declaration.len() as u64,
                origin: OriginId(1),
                helpers: vec![],
            },
            SymbolBindingV1 {
                target: make,
                declaration_start: declaration.len() as u64,
                declaration_end: (declaration.len() + function.len()) as u64,
                origin: OriginId(1),
                helpers: vec![],
            },
        ],
        helper_imports: vec![],
        codec_projections: vec![],
        range_bindings: vec![],
        range_companion: None,
    };
    (request, types, projection)
}
pub struct Bundle(pub Vec<ArtifactFile>);
impl TargetArtifactBytesV1 for Bundle {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}
pub fn admission(
    resource: &ArtifactFile,
    binding: TargetRequestBindingV1,
    limits: RenderLimits,
) -> TargetResourceAdmissionV1 {
    TargetResourceAdmissionV1 {
        expected_binding: binding,
        resource: ArtifactRefV1 {
            path: resource.path.clone(),
            kind: resource.kind,
            media_type: resource.media_type.clone(),
            bytes: resource.bytes.len() as u64,
            content: resource.content.clone(),
            origin_ids: resource.origin_ids.clone(),
        },
        limits,
    }
}
pub fn retag(resource: &mut ArtifactFile, admission: &mut TargetResourceAdmissionV1) {
    resource.content = digest(&resource.bytes);
    admission.resource.content = resource.content.clone();
    admission.resource.bytes = resource.bytes.len() as u64;
}
pub fn replace(
    resource: &mut ArtifactFile,
    admission: &mut TargetResourceAdmissionV1,
    old: &str,
    new: &str,
) {
    let bytes = String::from_utf8(resource.bytes.clone()).unwrap();
    assert!(
        bytes.contains(old),
        "fixture must reach the intended mutation"
    );
    resource.bytes = bytes.replacen(old, new, 1).into_bytes();
    retag(resource, admission);
}
/// Public structural source-envelope fixture; never a compiler proof.
pub fn assemble_fixture(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    control: lwy_codegen::semantic::render_control::SourceRenderControlV1<'_>,
) -> Result<SourceTargetTypesV1, lwy_codegen::semantic::render_control::SourceTypeRenderErrorV1> {
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: projection.binding.profile.clone(),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Npm,
                identity: "fixture".into(),
                version: "1.0.0".into(),
                content: digest(b"fixture package"),
                public_entry: "fixture".into(),
            },
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 256,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let inputs = TargetResourceInputsV1 {
        declarations: projection.declarations.clone(),
        support_types: vec![],
    };
    let options = SourceTargetRenderOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
        control,
    };
    let validation = lwy_codegen::semantic::validate::RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    assemble_source_target_types_v1(request, types, projection, &options, &validation, None)
}

#[derive(Clone, Copy, Debug)]
pub enum OriginalMappingCase {
    Reversed,
    Escape,
    Control,
    Digest,
    Empty,
    Dangling,
}
pub const ORIGINAL_MAPPING_CASES: [OriginalMappingCase; 6] = [
    OriginalMappingCase::Reversed,
    OriginalMappingCase::Escape,
    OriginalMappingCase::Control,
    OriginalMappingCase::Digest,
    OriginalMappingCase::Empty,
    OriginalMappingCase::Dangling,
];
pub fn original_mapping() -> GeneratedMapping {
    GeneratedMapping {
        artifact: "original-request.ts".into(),
        artifact_content: digest(b"previous generation"),
        generated: ByteRange { start: 1, end: 2 },
        origins: vec![OriginId(1)],
        role: MappingRole::GeneratedGlue,
    }
}
pub fn corrupt_original_mapping(mapping: &mut GeneratedMapping, case: OriginalMappingCase) {
    match case {
        OriginalMappingCase::Reversed => mapping.generated = ByteRange { start: 1, end: 0 },
        OriginalMappingCase::Escape => mapping.artifact = "../original-request.ts".into(),
        OriginalMappingCase::Control => mapping.artifact = "original\u{7f}-request.ts".into(),
        OriginalMappingCase::Digest => mapping.artifact_content = Digest("bad".into()),
        OriginalMappingCase::Empty => mapping.origins.clear(),
        OriginalMappingCase::Dangling => mapping.origins = vec![OriginId(999)],
    }
}
pub fn original_mapping_error(case: OriginalMappingCase) -> TargetResourceReadErrorV1 {
    match case {
        OriginalMappingCase::Digest => TargetResourceReadErrorV1::Encoding,
        OriginalMappingCase::Dangling => TargetResourceReadErrorV1::MissingReference,
        _ => TargetResourceReadErrorV1::GraphInvalid,
    }
}
pub fn mapping_wire(mapping: &GeneratedMapping) -> String {
    // Test records follow the closed public wire schema. Chosen path/digest
    // strings contain no quote/backslash/C0 byte, so literal UTF-8 is canonical.
    let origins = mapping
        .origins
        .iter()
        .map(|id| format!("\"{}\"", id.0))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"artifact\":\"{}\",\"artifact_content\":\"{}\",\"generated\":{{\"start\":\"{}\",\"end\":\"{}\"}},\"origins\":[{}],\"role\":{{\"tag\":\"GeneratedGlue\",\"fields\":[]}}}}",
        mapping.artifact,
        mapping.artifact_content.0,
        mapping.generated.start,
        mapping.generated.end,
        origins
    )
}

mod composition;
#[allow(unused_imports)]
pub use composition::*;
