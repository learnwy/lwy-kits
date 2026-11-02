//! Static source-neutral fixture identity, with no compiler or runtime capability.
use crate::semantic::{graph::*, target_resource::*};
use sha2::{Digest as _, Sha256};
pub(super) fn digest(bytes: &[u8]) -> Digest {
    Digest(format!("{:x}", Sha256::digest(bytes)))
}
pub(super) fn revision(component: &str) -> Revision {
    Revision {
        component: component.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(component.as_bytes()),
    }
}
pub(super) fn package() -> PackageInstanceId {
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
pub(super) fn symbol(name: &str, kind: DeclarationKind) -> RenderSymbolId {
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
pub(super) fn binding() -> TargetRequestBindingV1 {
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
