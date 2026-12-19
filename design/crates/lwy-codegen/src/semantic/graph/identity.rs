//! Value identities; no compiler handles or ambient source lookup.
/// SHA-256 content identity, encoded as 64 lowercase hexadecimal digits.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest(pub String);
/// Versioned semantic or helper contract.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision {
    /// ASCII component identity.
    pub component: String,
    /// Incompatible contract revision.
    pub major: u32,
    /// Additive revision.
    pub minor: u32,
    /// Patch revision.
    pub patch: u32,
    /// Exact contract content.
    pub content: Digest,
}
/// Semantic package version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemVersion {
    /// Major version.
    pub major: u32,
    /// Minor version.
    pub minor: u32,
    /// Patch version.
    pub patch: u32,
    /// Semver prerelease identifiers.
    pub prerelease: Option<String>,
    /// Semver build identifiers.
    pub build: Option<String>,
}
/// Exact package instance; equal names alone do not unify packages.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageInstanceId {
    /// ASCII package identity.
    pub name: String,
    /// Package version.
    pub version: SemVersion,
    /// Locked source content.
    pub source: Digest,
}
/// Module identity independent of physical file paths.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleId {
    /// Owning package.
    pub package: PackageInstanceId,
    /// Nonempty semantic identifier path.
    pub path: Vec<String>,
}
/// Declaration identity projected by the compiler adapter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderSymbolId {
    /// Defining module.
    pub module: ModuleId,
    /// Nonempty declaration/member path.
    pub declaration_path: Vec<String>,
    /// Declaration category.
    pub kind: DeclarationKind,
    /// Deterministic local/parameter/method occurrence ordinal.
    pub occurrence: Option<u64>,
}
/// An index local to one semantic graph, never a stable native layout identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId(pub u32);
/// An index local to one origin table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OriginId(pub u64);
/// Closed declaration categories in renderer identity projections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeclarationKind {
    /// Record category.
    Record,
    /// Enum category.
    Enum,
    /// Union category.
    Union,
    /// Newtype category.
    Newtype,
    /// Alias category.
    Alias,
    /// Function category.
    Function,
    /// Constant category.
    Constant,
    /// Trait category.
    Trait,
    /// Method category.
    Method,
    /// ResourceKind category.
    ResourceKind,
    /// Capability category.
    Capability,
    /// Library category.
    Library,
    /// Operation category.
    Operation,
    /// Codec category.
    Codec,
    /// Slot category.
    Slot,
    /// BuiltinType category.
    BuiltinType,
    /// Field category.
    Field,
    /// Case category.
    Case,
    /// Parameter category.
    Parameter,
    /// Local category.
    Local,
    /// TypeParameter category.
    TypeParameter,
    /// ConstParameter category.
    ConstParameter,
    /// ImportAlias category.
    ImportAlias,
}
