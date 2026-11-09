//! Concrete shape records. There is no arbitrary target type string.
use super::{OriginId, RenderSymbolId, Revision, TypeId};
use crate::semantic::request::OperationRef;
/// Source visibility retained by emitted APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Visibility {
    /// Private category.
    Private,
    /// Public category.
    Public,
}
/// Exact scalar distinctions; Decimal is never a floating surrogate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ScalarKind {
    /// Bool category.
    Bool,
    /// Unit category.
    Unit,
    /// Never category.
    Never,
    /// Int8 category.
    Int8,
    /// Int16 category.
    Int16,
    /// Int32 category.
    Int32,
    /// Int64 category.
    Int64,
    /// UInt8 category.
    UInt8,
    /// UInt16 category.
    UInt16,
    /// UInt32 category.
    UInt32,
    /// UInt64 category.
    UInt64,
    /// Float32 category.
    Float32,
    /// Float64 category.
    Float64,
    /// BigInt category.
    BigInt,
    /// Decimal category.
    Decimal,
    /// Scalar category.
    Scalar,
    /// String category.
    String,
    /// Bytes category.
    Bytes,
    /// Regex category.
    Regex,
    /// Duration category.
    Duration,
    /// Json category.
    Json,
}
impl ScalarKind {
    /// Width, signedness and native NumericValue kind for a fixed source integer.
    pub fn fixed_integer(self) -> Option<(u32, bool, u32)> {
        Some(match self {
            Self::Int8 => (8, true, 0),
            Self::Int16 => (16, true, 1),
            Self::Int32 => (32, true, 2),
            Self::Int64 => (64, true, 3),
            Self::UInt8 => (8, false, 4),
            Self::UInt16 => (16, false, 5),
            Self::UInt32 => (32, false, 6),
            Self::UInt64 => (64, false, 7),
            _ => return None,
        })
    }
}
/// Callable execution mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CallMode {
    /// Sync category.
    Sync,
    /// Async category.
    Async,
}
/// Parameter ownership.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ownership {
    /// Value category.
    Value,
    /// Own category.
    Own,
    /// Borrow category.
    Borrow,
}
/// Return ownership.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReturnOwnership {
    /// Value category.
    Value,
    /// Owned category.
    Owned,
}
/// Compiler-owned non-storable runtime token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuntimeTokenKind {
    /// Scope category.
    Scope,
    /// Grant category.
    Grant,
    /// Borrow category.
    Borrow,
}
/// Closed standard-library representation roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OpaqueRole {
    /// Effect category.
    Effect,
    /// Transition category.
    Transition,
    /// Slot category.
    Slot,
    /// View category.
    View,
    /// EventBinding category.
    EventBinding,
}
/// Wire lanes remain explicitly separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CodecProfile {
    /// LegacyDeclV1 category.
    LegacyDeclV1,
    /// CheckedLegacyV1 category.
    CheckedLegacyV1,
    /// PortableJsonV1 category.
    PortableJsonV1,
}

/// A specialized nominal declaration identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConcreteTypeIdentity {
    /// Defining declaration, including exact package content.
    pub declaration: RenderSymbolId,
    /// Fully specialized type arguments.
    pub type_arguments: Vec<TypeId>,
    /// Fully evaluated const arguments.
    pub const_arguments: Vec<u64>,
    /// Complete original argument order, including concrete codec profiles.
    pub argument_order: Vec<super::NominalArgumentV1>,
}
/// A record or union payload field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedField {
    /// Semantic identifier.
    pub name: String,
    /// Exact wire spelling.
    pub wire_name: String,
    /// Underlying T for an optional field; never a synthesized Presence wrapper.
    pub ty: TypeId,
    /// Absent/present storage is synthesized once by the emitter.
    pub optional: bool,
    /// Constructor/access visibility.
    pub visibility: Visibility,
    /// Source-neutral provenance.
    pub origin: OriginId,
}
/// A closed enum case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumCase {
    /// Semantic identifier.
    pub name: String,
    /// Exact serialized string.
    pub wire_name: String,
    /// Whether external construction is admitted.
    pub constructor_visibility: Visibility,
}
/// A tagged union case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnionCase {
    /// Semantic identifier.
    pub name: String,
    /// Exact wire tag.
    pub tag: String,
    /// Ordered payload fields.
    pub fields: Vec<RenderedField>,
    /// Whether external construction is admitted.
    pub constructor_visibility: Visibility,
}
/// A concrete callable parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    /// Concrete type.
    pub ty: TypeId,
    /// Move/borrow/value convention.
    pub ownership: Ownership,
}
/// A fully specialized function signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Callable {
    /// Sync or async call.
    pub mode: CallMode,
    /// Ordered parameters.
    pub parameters: Vec<Parameter>,
    /// Concrete result type.
    pub returns: TypeId,
    /// Result ownership.
    pub return_ownership: ReturnOwnership,
    /// Finite declared operations, not implementations.
    pub effects: Vec<OperationRef>,
}
/// One finite concrete shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeShape {
    /// Exact primitive family.
    Scalar(ScalarKind),
    /// Ordered product.
    Tuple(Vec<TypeId>),
    /// Fixed-length immutable array.
    Array {
        /// Element type.
        element: TypeId,
        /// Evaluated length.
        length: u64,
    },
    /// Immutable list.
    List(TypeId),
    /// Keyed immutable map.
    Map {
        /// Key type.
        key: TypeId,
        /// Value type.
        value: TypeId,
    },
    /// Immutable set.
    Set(TypeId),
    /// None or some.
    Option(TypeId),
    /// Null or value.
    Nullable(TypeId),
    /// Absent or present.
    Presence(TypeId),
    /// Ordinary success/error sum.
    Result {
        /// Success type.
        ok: TypeId,
        /// Error type.
        error: TypeId,
    },
    /// Affine-aware success/error envelope.
    Outcome {
        /// Success type.
        success: TypeId,
        /// Error type.
        error: TypeId,
    },
    /// Fixed-integer range.
    Range(TypeId),
    /// Function type, with no body or capture data.
    Callable(Callable),
    /// Nominal immutable record.
    Record {
        /// Concrete identity.
        identity: ConcreteTypeIdentity,
        /// Ordered fields.
        fields: Vec<RenderedField>,
    },
    /// Nominal string enum.
    Enum {
        /// Concrete identity.
        identity: ConcreteTypeIdentity,
        /// Closed cases.
        cases: Vec<EnumCase>,
    },
    /// Nominal tagged sum.
    Union {
        /// Concrete identity.
        identity: ConcreteTypeIdentity,
        /// Wire tag key.
        tag: String,
        /// Closed cases.
        cases: Vec<UnionCase>,
    },
    /// Nominal wrapper. Construction is always module-private.
    Newtype {
        /// Concrete identity.
        identity: ConcreteTypeIdentity,
        /// Wrapped value.
        underlying: TypeId,
    },
    /// Affine asynchronous task.
    Task {
        /// Success type.
        success: TypeId,
        /// Error type.
        error: TypeId,
    },
    /// Affine resource kind.
    Resource(RenderSymbolId),
    /// Affine stream.
    Stream {
        /// Element type.
        element: TypeId,
        /// Error type.
        error: TypeId,
    },
    /// Non-storable runtime token.
    RuntimeToken {
        /// Closed token role.
        kind: RuntimeTokenKind,
        /// Optional associated resource.
        resource: Option<TypeId>,
    },
    /// Schema-specific codec value.
    Codec {
        /// Value type.
        value: TypeId,
        /// Exact wire lane.
        profile: CodecProfile,
    },
    /// One of the explicitly admitted standard-library abstractions.
    LibraryOpaque {
        /// Checked concrete declaration identity.
        identity: ConcreteTypeIdentity,
        /// Closed role.
        role: OpaqueRole,
        /// Concrete representation arguments.
        arguments: Vec<TypeId>,
        /// Exact public representation contract.
        representation_contract: Revision,
    },
}
/// One requested derive; capabilities are checked structurally, never inferred from a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derive {
    /// Eq, Hash, Ord, StateData, Debug or Serializable.
    pub protocol: String,
    /// Required exactly for Serializable.
    pub codec_profile: Option<CodecProfile>,
}
/// One graph definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeNode {
    /// Unique graph-local ID.
    pub id: TypeId,
    /// Provenance in the request's table.
    pub origin: OriginId,
    /// Fully concrete shape.
    pub shape: TypeShape,
    /// Requested derived capabilities.
    pub derives: Vec<Derive>,
}
/// Transparent alias with its own exported identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeAlias {
    /// Alias declaration (not the underlying nominal identity).
    pub symbol: RenderSymbolId,
    /// Expanded concrete target; aliases cannot reference alias IDs.
    pub target: TypeId,
    /// Export visibility.
    pub visibility: Visibility,
    /// Provenance.
    pub origin: OriginId,
}
/// Versioned finite structural graph, independent of compiler HIR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticTypeGraph {
    /// Must be lwy.semantic-types.
    pub schema: String,
    /// Supported schema major (1).
    pub major: u32,
    /// Negotiated schema minor (currently 0).
    pub minor: u32,
    /// Exact language semantics used by the adapter.
    pub semantics: Revision,
    /// Definitions; IDs need not be sequence offsets.
    pub nodes: Vec<TypeNode>,
    /// Requested roots.
    pub roots: Vec<TypeId>,
    /// Named aliases sharing an underlying representation.
    pub aliases: Vec<TypeAlias>,
}
