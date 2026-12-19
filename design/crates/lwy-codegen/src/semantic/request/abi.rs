//! Native ABI values owned by DESIGN, never imported from LANG.
use crate::semantic::graph::Revision;
/// Calling convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CallingConvention {
    /// C convention.
    C,
    /// TargetNative convention.
    TargetNative,
}
/// Native byte order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Endianness {
    /// Little convention.
    Little,
    /// Big convention.
    Big,
}
/// Native layout stability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AbiLayout {
    /// OpaqueV1 convention.
    OpaqueV1,
    /// ExactBuildInternal convention.
    ExactBuildInternal,
}
/// Foreign frames never admit unwinding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PanicExceptionMode {
    /// NoForeignUnwind convention.
    NoForeignUnwind,
}

/// Exact native ABI projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderAbiContract {
    /// Public ABI identity.
    pub id: String,
    /// Positive major revision.
    pub major: u32,
    /// Compatible minor revision.
    pub minor: u32,
    /// Calling convention.
    pub calling_convention: CallingConvention,
    /// Explicit native target triple.
    pub target_triple: String,
    /// Native pointer width.
    pub pointer_bits: u32,
    /// Must be eight.
    pub byte_bits: u32,
    /// Native byte order.
    pub endianness: Endianness,
    /// Stable exports require opaque layout.
    pub layout: AbiLayout,
    /// Optional allocator identity.
    pub allocator_id: Option<String>,
    /// Explicit no-unwind convention.
    pub panic_exception_mode: PanicExceptionMode,
    /// Thread/queue contract identity.
    pub thread_contract: Revision,
}
