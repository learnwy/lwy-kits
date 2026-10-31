//! Source-neutral layout metadata contains no behavior or captured values.
use crate::semantic::{graph::*, symbol::EmittedSymbol};
/// One closed frame slot kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameSlotKindV1 {
    /// Ordinary concrete value.
    Value(TypeId),
    /// Affine guard ownership.
    OwnedGuard(TypeId),
    /// Scope identity.
    ScopeId,
    /// Task identity.
    TaskId,
    /// Region identity.
    RegionId,
    /// Invocation identity.
    InvocationId,
    /// Checked concrete closure environment.
    Environment(TypeId),
    /// Continuation control index.
    ControlIndex,
}
/// Ordered slot declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameSlotV1 {
    /// Semantic identifier.
    pub name: String,
    /// Provenance.
    pub origin: OriginId,
    /// Closed slot role.
    pub kind: FrameSlotKindV1,
}
/// Finite concrete layout selected by the source-plan owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameLayoutV1 {
    /// Full source symbol identity.
    pub symbol: RenderSymbolId,
    /// Layout provenance.
    pub origin: OriginId,
    /// Ordered slots.
    pub slots: Vec<FrameSlotV1>,
}
/// A returned slot's actual index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameSlotIndexV1 {
    /// Semantic slot name.
    pub name: String,
    /// Index in the ordered layout.
    pub index: u32,
}
/// Actual emitted frame declarations and operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameSymbolsV1 {
    /// Full layout identity.
    pub symbol: RenderSymbolId,
    /// Frame type declaration.
    pub type_symbol: EmittedSymbol,
    /// Initial frame construction.
    pub create: EmittedSymbol,
    /// Ordinary root drain, never resource close.
    pub drop_values: EmittedSymbol,
    /// Affine guard transfer.
    pub transfer_guard: EmittedSymbol,
    /// Exact ordered slot indexes.
    pub slots: Vec<FrameSlotIndexV1>,
}
