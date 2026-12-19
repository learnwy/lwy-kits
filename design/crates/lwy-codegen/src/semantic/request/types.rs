//! Public value types for this boundary.
use crate::semantic::{
    codec_plan::CodecRequest,
    graph::*,
    request::{HelperContract, OriginTable, RenderAbiContract},
};
/// Kotlin compilation route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KotlinRoute {
    /// Jvm convention.
    Jvm,
    /// Android convention.
    Android,
    /// Native convention.
    Native,
}

/// Exact supported target dialects. Fixed versions are encoded by the variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// ES2022 ESM with strict typing.
    TypeScript,
    /// Swift language 6.
    Swift,
    /// Kotlin with an explicit route and optional JVM target.
    Kotlin {
        /// Backend route.
        route: KotlinRoute,
        /// Required on JVM/Android, absent on native.
        jvm_target: Option<u32>,
    },
    /// Rust edition 2024.
    Rust,
    /// C++20.
    Cpp,
    /// Hosted C17.
    C,
}
/// Finite explicitly admitted renderer budgets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderLimits {
    /// Maximum graph definitions.
    pub type_nodes: u64,
    /// Maximum output files.
    pub artifact_files: u32,
    /// Maximum output bytes.
    pub artifact_bytes: u64,
    /// Maximum structural validation/planning work units.
    pub steps: u64,
}
/// Source module to target module mapping; target components are symbol tokens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleName {
    /// Exact source module identity.
    pub module: ModuleId,
    /// Nonempty target module components.
    pub target: Vec<String>,
}
/// Explicit monomorphic native wrapper request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderExport {
    /// Source function identity, not a compiler reference.
    pub function: RenderSymbolId,
    /// Concrete callable node including effects and ownership.
    pub callable: TypeId,
    /// Fully specialized type arguments.
    pub type_arguments: Vec<TypeId>,
    /// Fully evaluated const arguments.
    pub const_arguments: Vec<u64>,
    /// Exported semantic identifier.
    pub name: String,
    /// Exact native ABI contract.
    pub abi: RenderAbiContract,
}
/// Renderer-owned boundary request; contains no source checker or runtime implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeEmissionRequest {
    /// Finite concrete types.
    pub graph: SemanticTypeGraph,
    /// Exact target dialect.
    pub dialect: Dialect,
    /// Explicit module mappings.
    pub module_names: Vec<ModuleName>,
    /// Concrete native function wrappers.
    pub native_exports: Vec<RenderExport>,
    /// Named schema-specific codec requests.
    pub codecs: Vec<CodecRequest>,
    /// Public helper declarations only.
    pub helper_contracts: Vec<HelperContract>,
    /// Source-neutral origin projection.
    pub origins: OriginTable,
    /// Explicit budgets, never ambient process limits.
    pub limits: RenderLimits,
}
