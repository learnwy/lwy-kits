//! Actual stable typed construction ABI, without runtime/loader authority.
mod emission;
mod sum;
mod keyed;
pub(in crate::semantic::render::rust) mod input;
pub(super) mod aggregate;
use crate::semantic::{
    graph::{Digest, TypeId},
    request::ByteRange,
    symbol::EmittedSymbol,
};
pub(super) use emission::emit;

/// One original field's concrete stage methods in the generated construction class.
pub struct RustConstructionStageV1 {
    /// Exact stored field type, including its actual Presence carrier.
    pub stored: TypeId,
    /// Original supplied field type.
    pub supplied: TypeId,
    /// Typed stored-root stage method.
    pub stage: EmittedSymbol,
    /// Actual stage declaration range.
    pub span: ByteRange,
    /// Whether the actual stage parameter borrows its public target carrier.
    pub borrowed: bool,
    /// Present only for an optional field's actual underlying-value adapter.
    pub supply: Option<(EmittedSymbol, ByteRange, bool)>,
}
/// Immutable physical construction ABI; this issues no Source/runtime permission.
pub struct RustConstructionV1 {
    /// Original constructed graph type.
    pub ty: TypeId,
    /// Original semantic case member, if any.
    pub member: Option<String>,
    /// Actual concrete frame declaration.
    pub frame: EmittedSymbol,
    /// Exact class declaration range.
    pub span: ByteRange,
    /// Work/Entries opener, before every argument acquisition.
    pub open: (EmittedSymbol, ByteRange),
    /// Declaration-ordered actual typed stages.
    pub stages: Vec<RustConstructionStageV1>,
    /// Actual original record-base stage, distinct from explicit fields.
    pub base: Option<(EmittedSymbol, ByteRange)>,
    /// A homogeneous positional stage, repeated for original List/Array inputs.
    pub repeat: Option<RustConstructionStageV1>,
    /// Whether open receives the actual supplied input count.
    pub counted: bool,
    /// Work/Store/Entries finish and protected candidate result.
    pub finish: (EmittedSymbol, ByteRange),
    /// Explicit reverse retirement, with no useful Work required.
    pub retire: (EmittedSymbol, ByteRange),
    pub(super) projection: bool,
    pub(super) artifact: Digest,
}
