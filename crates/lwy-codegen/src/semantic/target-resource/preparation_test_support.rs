//! Synthetic request metadata shared by preparation unit tests.
use crate::semantic::{graph::*, request::*, target_resource::*};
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
pub fn request() -> TypeEmissionRequest {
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
                    editor_version: None,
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
    TypeEmissionRequest {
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
    }
}
