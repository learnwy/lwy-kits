//! Explicit package and helper selections from the accepted public profile schema.
use super::{FrameLayoutV1, TargetConventionV1};
use crate::semantic::{graph::*, request::*};
/// Public package ecosystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageEcosystemV1 {
    /// npm package.
    Npm,
    /// SwiftPM package.
    Swiftpm,
    /// Gradle artifact.
    Gradle,
    /// Cargo package.
    Cargo,
    /// CMake package.
    Cmake,
}
/// Exact public native or language-module package selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativePackageRef {
    /// Package ecosystem.
    pub ecosystem: PackageEcosystemV1,
    /// Public package identity.
    pub identity: String,
    /// Exact selected version.
    pub version: String,
    /// Locked content digest.
    pub content: Digest,
    /// Explicit public import entry.
    pub public_entry: String,
}
/// Exact public profile selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileId {
    /// Profile identity.
    pub id: String,
    /// Exact profile content.
    pub revision: Revision,
}
/// Public target symbol category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetSymbolKindV1 {
    /// Language function.
    Function,
    /// Static member function.
    StaticFunction,
    /// Exported C ABI symbol.
    ExportedCSymbol,
}
/// Explicit qualified import; never source text or installed discovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetSymbol {
    /// Exact package.
    pub package: NativePackageRef,
    /// Ordered module tokens.
    pub module: Vec<String>,
    /// Target symbol token.
    pub name: String,
    /// Callable category.
    pub kind: TargetSymbolKindV1,
}
/// Language modules do not fabricate native pointer widths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundaryAbi {
    /// Pure language-module contract.
    LanguageModule {
        /// Exact language boundary revision.
        contract: Revision,
    },
    /// Native boundary with the existing full ABI contract.
    Native {
        /// Exact existing native ABI.
        contract: RenderAbiContract,
    },
}
/// One confined module output root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetModuleRootV1 {
    /// Exact source module.
    pub module: ModuleId,
    /// Confined logical path.
    pub path: String,
}
/// Explicit package assembly plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetPackagePlanV1 {
    /// Selected profile.
    pub profile: ProfileId,
    /// Output package.
    pub package: NativePackageRef,
    /// Exact module roots.
    pub module_roots: Vec<TargetModuleRootV1>,
    /// Explicit public dependencies.
    pub dependencies: Vec<NativePackageRef>,
    /// Positive target identifier length limit.
    pub symbol_limit: u32,
}
/// A selected real public helper declaration and target import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetHelperBindingV1 {
    /// Exact requirement.
    pub requirement: HelperRequirement,
    /// Contract-local callable identity.
    pub symbol_id: String,
    /// Exact public signature.
    pub declaration: DeclSignature,
    /// Actual public import tokens.
    pub target: TargetSymbol,
    /// Explicit language or native contract.
    pub abi: BoundaryAbi,
    /// Target convention.
    pub convention: TargetConventionV1,
    /// Binding contract revision.
    pub contract: Revision,
}
/// Explicit closed library representation selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpaqueBindingV1 {
    /// Exact library declaration.
    pub declaration: RenderSymbolId,
    /// Closed representation role.
    pub role: OpaqueRole,
    /// Exact representation contract.
    pub representation: Revision,
    /// Declared type arity.
    pub type_arity: u32,
    /// Actual representation operations.
    pub operations: Vec<TargetHelperBindingV1>,
}
/// Shared options; no target emission body or compiler capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetRenderOptionsV1 {
    /// Package and dependency plan.
    pub package: TargetPackagePlanV1,
    /// Explicit public helper bindings.
    pub bindings: Vec<TargetHelperBindingV1>,
    /// Closed opaque layouts.
    pub opaque: Vec<OpaqueBindingV1>,
    /// Checked concrete frame metadata.
    pub layouts: Vec<FrameLayoutV1>,
}
