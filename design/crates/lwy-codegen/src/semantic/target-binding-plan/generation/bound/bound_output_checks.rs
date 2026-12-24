//! Synthetic private-owner boundary tests; these do not qualify pre/final admission.
use super::super::super::owner::Owned;
use super::super::super::*;
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
};
use std::cell::Cell;
struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
fn digest() -> Digest {
    use sha2::{Digest as _, Sha256};
    Digest(format!(
        "{:x}",
        Sha256::digest(b"synthetic substitution contract")
    ))
}
pub(in crate::semantic::target_binding_plan) fn symbol(name: &str) -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: "synthetic.substitution".into(),
                version: SemVersion {
                    major: 1,
                    minor: 0,
                    patch: 0,
                    prerelease: None,
                    build: None,
                },
                source: digest(),
            },
            path: vec!["fixture".into()],
        },
        declaration_path: vec![name.into()],
        kind: DeclarationKind::BuiltinType,
        occurrence: None,
    }
}
pub(in crate::semantic::target_binding_plan) fn request() -> TypeEmissionRequest {
    let revision = Revision {
        component: "synthetic".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(),
    };
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision,
            nodes: vec![],
            roots: vec![],
            aliases: vec![],
        },
        dialect: Dialect::Rust,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: digest(),
            entries: vec![],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 1_000_000,
        },
    }
}

fn finalized(
    request: &TypeEmissionRequest,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> FinalizedTargetBoundTypesV1 {
    let identity = owner.bind_identity().unwrap();
    owner
        .with_wire(
            request,
            |k| {
                let revision = request.graph.semantics.clone();
                let binding = TargetRequestBindingV1 {
                    request: RequestInstanceV1 {
                        authority: "synthetic".into(),
                        instance: "0".repeat(32),
                        generation: 1,
                    },
                    compiler: revision.clone(),
                    design_contract: revision.clone(),
                    projection_contract: revision.clone(),
                    semantics: revision.clone(),
                    profile: revision.clone(),
                    inputs: vec![],
                };
                let plan = TargetBindingPlanV1 {
                    schema: "lwy.target-binding-plan".into(),
                    major: 1,
                    minor: 0,
                    contract: revision,
                    binding: binding.clone(),
                    library: symbol("owner").module.package,
                    bundle_content: digest(),
                    index: vec![],
                    instances: vec![],
                };
                let owned = Owned::copy(&plan, k)?;
                let resolved = ResolvedTargetBindingPlanV1 {
                    owned,
                    terminal: Cell::new(None),
                };
                let types = TargetTypesV1 {
                    rendered: RenderedTypes {
                        files: vec![],
                        symbols: vec![],
                        alias_symbols: vec![],
                        helper_requirements: vec![],
                        origins: request.origins.clone(),
                    },
                    api: TargetTypeApiV1 {
                        schema: "lwy.target-type-api".into(),
                        major: 1,
                        minor: 0,
                        dialect: request.dialect.clone(),
                        operations: vec![],
                        frames: vec![],
                        requirements: vec![],
                    },
                };
                let output = TargetBoundTypesV1 {
                    types: Some(types),
                    binding,
                    plan: resolved,
                    cleanup: Cleanup::new(0)?,
                    body_links: Vec::new(),
                };
                Ok::<_, TargetBindingReadErrorV1>(FinalizedTargetBoundTypesV1 { output, identity })
            },
            super::super::super::error::rejected,
        )
        .unwrap()
}

#[cfg(test)]
mod tests;
