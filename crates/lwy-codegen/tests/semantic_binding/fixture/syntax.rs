//! Synthetic full syntax producer/resource fixture, without source-checker authority.
use crate::fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_binding_plan::*, target_resource::*,
    target_types::*,
};
#[path = "syntax_build.rs"]
mod build;
#[path = "syntax_inputs.rs"]
mod inputs;
pub struct SyntaxFixture {
    pub request: TypeEmissionRequest,
    pub types: TargetTypesV1,
    pub projection: TargetResourceProjectionV1,
    pub plan: TargetBindingPlanV1,
    pub package: TargetPackagePlanV1,
    pub maps: Vec<(DeclType, TargetTypeRefV1)>,
    pub scalars: Vec<(ScalarKind, RenderSymbolId)>,
    pub constructors: Vec<(BindingConstructorKindV1, RenderSymbolId)>,
    pub body: FiniteHelperBodyV1,
    pub dependencies: Vec<HelperRequirement>,
    pub resources: Vec<SourceResourceRefV1>,
    pub span: u64,
}
pub fn declaration(symbol: RenderSymbolId, types: usize, consts: usize) -> DeclarationBindingV1 {
    DeclarationBindingV1 {
        symbol,
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: (0..types)
                .map(|i| TypeParameterDecl {
                    name: format!("T{i}"),
                    bounds: vec![],
                })
                .collect(),
            const_parameters: (0..consts)
                .map(|i| ConstParameterDecl {
                    name: format!("N{i}"),
                })
                .collect(),
            codec_profile_parameters: vec![],
        },
    }
}
pub fn parameter(ty: DeclType, index: usize) -> ParameterDecl {
    ParameterDecl {
        name: format!("p{index}"),
        ty,
        ownership: Ownership::Value,
    }
}
pub fn named(symbol: RenderSymbolId, args: Vec<DeclArgument>) -> DeclType {
    DeclType::Named { symbol, args }
}
pub fn node(id: u32, shape: TypeShape) -> TypeNode {
    TypeNode {
        id: TypeId(id),
        origin: OriginId(1),
        shape,
        derives: vec![],
    }
}
pub fn reference(file: &ArtifactFile) -> ArtifactRefV1 {
    ArtifactRefV1 {
        path: file.path.clone(),
        kind: file.kind,
        media_type: file.media_type.clone(),
        bytes: file.bytes.len() as u64,
        content: file.content.clone(),
        origin_ids: file.origin_ids.clone(),
    }
}
