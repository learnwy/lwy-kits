//! Source-neutral helper signature values, not a second type checker.
use super::OperationRef;
use crate::semantic::graph::{CodecProfile, Ownership, RenderSymbolId, ReturnOwnership};
/// Declared call mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeclCallMode {
    /// Sync convention.
    Sync,
    /// Async convention.
    Async,
    /// SuspendingIntrinsic convention.
    SuspendingIntrinsic,
}

/// A declared type expression in helper metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclType {
    /// Local type-parameter index.
    Parameter(u32),
    /// Trait-owned Self type.
    SelfType,
    /// Named declaration with finite argument references.
    Named {
        /// Declaration identity.
        symbol: RenderSymbolId,
        /// Declared arguments.
        args: Vec<DeclArgument>,
    },
    /// Ordered tuple.
    Tuple(Vec<DeclType>),
    /// Nested callable signature.
    Callable(Box<DeclSignature>),
}
/// One declared generic argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclArgument {
    /// Type argument.
    Type(DeclType),
    /// Evaluated length.
    Length(u64),
    /// Local const parameter index.
    LengthParameter(u32),
    /// Exact codec lane.
    CodecProfile(CodecProfile),
    /// Local codec profile parameter index.
    CodecProfileParameter(u32),
}
/// A declared nominal trait bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundDecl {
    /// Trait identity.
    pub trait_symbol: RenderSymbolId,
    /// Bound arguments.
    pub arguments: Vec<DeclType>,
}
/// Declared type parameter and static bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeParameterDecl {
    /// Identifier.
    pub name: String,
    /// Static trait bounds.
    pub bounds: Vec<BoundDecl>,
}
/// Array-length const parameter. No other const kind is admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstParameterDecl {
    /// Identifier; the kind is always array_length_index.
    pub name: String,
}
/// One named helper parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterDecl {
    /// Identifier.
    pub name: String,
    /// Declared type.
    pub ty: DeclType,
    /// Ownership convention.
    pub ownership: Ownership,
}
/// Exact declaration signature metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclSignature {
    /// Generic type parameters.
    pub type_parameters: Vec<TypeParameterDecl>,
    /// Generic array-length parameters.
    pub const_parameters: Vec<ConstParameterDecl>,
    /// Generic codec profile parameters.
    pub codec_profile_parameters: Vec<String>,
    /// Ordered named parameters.
    pub parameters: Vec<ParameterDecl>,
    /// Declared return type.
    pub returns: DeclType,
    /// Result ownership.
    pub return_ownership: ReturnOwnership,
    /// Declared execution mode.
    pub call_mode: DeclCallMode,
    /// Finite declared operations.
    pub effects: Vec<OperationRef>,
}
