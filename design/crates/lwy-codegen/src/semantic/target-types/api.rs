//! Request-local operation and frame indexes, never durable source capabilities.
use super::FrameSymbolsV1;
use crate::semantic::{graph::*, request::*, symbol::*};

/// A concrete graph type or admitted public library instance.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[expect(
    clippy::large_enum_variant,
    reason = "The accepted public reference DTO retains its direct declaration field; recursive references are disposed through the owned iterative cleanup."
)]
pub enum TargetTypeRefV1 {
    /// Request-local graph reference.
    Graph(TypeId),
    /// Fully concrete support declaration and its finite type arguments.
    Library {
        /// Exact declaration identity.
        declaration: RenderSymbolId,
        /// Ordered concrete arguments; no unresolved source parameters.
        arguments: Vec<TargetTypeRefV1>,
    },
}

/// Closed operation roles, separate from the frozen structural SymbolRole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValueOperationRoleV1 {
    /// Value construction.
    Make,
    /// Union or enum case construction.
    CaseMake,
    /// Member projection.
    Project,
    /// Immutable member update.
    Update,
    /// Closed matching view.
    MatchView,
    /// Foreign ingress validation.
    Validate,
    /// Ordinary root clone.
    Clone,
    /// Ordinary root release.
    Release,
    /// Semantic equality.
    Equal,
    /// Internal collection hash contribution.
    HashInternal,
    /// Semantic ordering.
    Compare,
    /// Bounded debug text.
    Debug,
    /// Materialize the selected immutable codec value.
    CodecValue,
    /// Selected codec encode.
    CodecEncode,
    /// Selected codec decode.
    CodecDecode,
    /// Selected codec conversion to semantic Json.
    CodecToJson,
    /// Selected codec conversion from semantic Json.
    CodecFromJson,
    /// Selected finite codec descriptor.
    CodecSchema,
    /// Selected explicit codec identity.
    CodecIdentity,
    /// Callable environment binding.
    CallableBind,
    /// Callable entry.
    CallableEntry,
    /// Affine move.
    AffineMove,
    /// Affine borrow.
    AffineBorrow,
    /// Affine disposal scheduling.
    AffineDispose,
}
impl ValueOperationRoleV1 {
    /// Whether this role must be associated with one explicit request codec.
    pub fn is_codec(self) -> bool {
        matches!(
            self,
            Self::CodecValue
                | Self::CodecEncode
                | Self::CodecDecode
                | Self::CodecToJson
                | Self::CodecFromJson
                | Self::CodecSchema
                | Self::CodecIdentity
        )
    }
}
/// Target visibility of an emitted operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetVisibilityV1 {
    /// Public package entry.
    Public,
    /// Defining module only.
    OwnerModule,
    /// Compiler composition only.
    CompilerPrivate,
}
/// Whether the implicit call context is present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetContextV1 {
    /// Explicit call context.
    Call,
    /// Context-free operation.
    None,
}
/// Concrete call convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetConventionV1 {
    /// Leaf call.
    Leaf,
    /// Runtime callback frame.
    CallbackFrame,
    /// Runtime intrinsic.
    RuntimeIntrinsic,
}
/// One concrete target parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetParameterV1 {
    /// Concrete type; encoded under the exact field identifier `type`.
    pub r#type: TargetTypeRefV1,
    /// Source ownership convention.
    pub ownership: Ownership,
}
/// Complete concrete signature; no target type strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConcreteTargetSignatureV1 {
    /// Implicit call-context selection.
    pub context: TargetContextV1,
    /// Ordered parameters.
    pub parameters: Vec<TargetParameterV1>,
    /// Concrete result type.
    pub returns: TargetTypeRefV1,
    /// Result ownership.
    pub return_ownership: ReturnOwnership,
    /// Target convention.
    pub convention: TargetConventionV1,
}
/// One actually emitted operation, keyed by the originating request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeOperationV1 {
    /// Original request TypeId.
    pub type_id: TypeId,
    /// Closed semantic operation role.
    pub role: ValueOperationRoleV1,
    /// Optional member identifier.
    pub member: Option<String>,
    /// Actual returned symbol.
    pub target: EmittedSymbol,
    /// Concrete signature.
    pub signature: ConcreteTargetSignatureV1,
    /// Package visibility.
    pub visibility: TargetVisibilityV1,
    /// Ordered parameter ownership, equal to the signature projection.
    pub ownership: Vec<Ownership>,
    /// Result ownership, equal to the signature projection.
    pub return_ownership: ReturnOwnership,
}
/// In-memory request-local API; the resource is its separate serialized owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetTypeApiV1 {
    /// Must be lwy.target-type-api.
    pub schema: String,
    /// Must be one.
    pub major: u32,
    /// Must be zero.
    pub minor: u32,
    /// Exact requested target dialect.
    pub dialect: Dialect,
    /// Ordered actual operations.
    pub operations: Vec<TypeOperationV1>,
    /// Actual frame symbols.
    pub frames: Vec<FrameSymbolsV1>,
    /// Exact required helper closure.
    pub requirements: Vec<HelperRequirement>,
}
/// Actual target output, distinct from validation or source-checking authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetTypesV1 {
    /// Existing complete artifact envelope.
    pub rendered: RenderedTypes,
    /// Request-local operation index.
    pub api: TargetTypeApiV1,
}
