//! The complete shape algebra with references substituted uniformly, including identities.
use crate::semantic::{graph::*, request::OperationRef, target_types::TargetTypeRefV1};
/// Dense resource-local definition index; never a cast from TypeId.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DefinitionIdV1(pub u32);
/// Full nominal identity with the reference domain made explicit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedIdentityV1<R> {
    /// Exact declaration identity.
    pub declaration: RenderSymbolId,
    /// Ordered concrete type arguments.
    pub type_arguments: Vec<R>,
    /// Exact evaluated const arguments.
    pub const_arguments: Vec<u64>,
    /// Complete original argument order; Type/Length consume the projections above.
    pub argument_order: Vec<NominalArgumentV1>,
}
/// A field retaining all source shape information.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedFieldV1<R> {
    /// Semantic identifier.
    pub name: String,
    /// Exact wire key.
    pub wire_name: String,
    /// Concrete reference in the selected domain.
    pub ty: R,
    /// Optional storage of the underlying T.
    pub optional: bool,
    /// Constructor/access visibility.
    pub visibility: Visibility,
    /// Provenance.
    pub origin: OriginId,
}
/// A tagged union case in the selected reference domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedUnionCaseV1<R> {
    /// Semantic identifier.
    pub name: String,
    /// Exact wire tag.
    pub tag: String,
    /// Ordered fields.
    pub fields: Vec<ProjectedFieldV1<R>>,
    /// Construction visibility.
    pub constructor_visibility: Visibility,
}
/// A concrete callable parameter in the selected domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedParameterV1<R> {
    /// Concrete reference.
    pub ty: R,
    /// Move/borrow/value convention.
    pub ownership: Ownership,
}
/// Complete callable metadata in the selected domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedCallableV1<R> {
    /// Execution mode.
    pub mode: CallMode,
    /// Ordered parameters.
    pub parameters: Vec<ProjectedParameterV1<R>>,
    /// Concrete result.
    pub returns: R,
    /// Result ownership.
    pub return_ownership: ReturnOwnership,
    /// Exact finite effects.
    pub effects: Vec<OperationRef>,
}
/// Exact 23-case TypeShape algebra with every TypeId position replaced by R.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectedTypeShapeV1<R> {
    /// Exact scalar distinction.
    Scalar(ScalarKind),
    /// Ordered product.
    Tuple(Vec<R>),
    /// Fixed array.
    Array {
        /// Element reference.
        element: R,
        /// Evaluated length.
        length: u64,
    },
    /// Immutable list.
    List(R),
    /// Immutable map.
    Map {
        /// Key reference.
        key: R,
        /// Value reference.
        value: R,
    },
    /// Immutable set.
    Set(R),
    /// None or some.
    Option(R),
    /// Null or value.
    Nullable(R),
    /// Absent or present.
    Presence(R),
    /// Ordinary result.
    Result {
        /// Success reference.
        ok: R,
        /// Error reference.
        error: R,
    },
    /// Affine-aware outcome.
    Outcome {
        /// Success reference.
        success: R,
        /// Error reference.
        error: R,
    },
    /// Fixed-integer Range.
    Range(R),
    /// Concrete callable.
    Callable(ProjectedCallableV1<R>),
    /// Nominal record.
    Record {
        /// Full concrete identity.
        identity: ProjectedIdentityV1<R>,
        /// Ordered fields.
        fields: Vec<ProjectedFieldV1<R>>,
    },
    /// Nominal string enum.
    Enum {
        /// Full concrete identity.
        identity: ProjectedIdentityV1<R>,
        /// Closed ordered cases.
        cases: Vec<EnumCase>,
    },
    /// Nominal tagged union.
    Union {
        /// Full concrete identity.
        identity: ProjectedIdentityV1<R>,
        /// Wire tag key.
        tag: String,
        /// Ordered cases and payload fields.
        cases: Vec<ProjectedUnionCaseV1<R>>,
    },
    /// Private nominal wrapper.
    Newtype {
        /// Full concrete identity.
        identity: ProjectedIdentityV1<R>,
        /// Underlying reference.
        underlying: R,
    },
    /// Affine task.
    Task {
        /// Success reference.
        success: R,
        /// Error reference.
        error: R,
    },
    /// Affine resource kind.
    Resource(RenderSymbolId),
    /// Affine stream.
    Stream {
        /// Element reference.
        element: R,
        /// Error reference.
        error: R,
    },
    /// Non-storable runtime token.
    RuntimeToken {
        /// Exact closed token role.
        kind: RuntimeTokenKind,
        /// Optional resource reference.
        resource: Option<R>,
    },
    /// Selected codec value.
    Codec {
        /// Concrete value reference.
        value: R,
        /// Exact wire profile.
        profile: CodecProfile,
    },
    /// One of the five admitted library representations.
    LibraryOpaque {
        /// Full concrete identity.
        identity: ProjectedIdentityV1<R>,
        /// Closed role.
        role: OpaqueRole,
        /// Concrete representation arguments.
        arguments: Vec<R>,
        /// Exact public representation contract.
        representation_contract: Revision,
    },
}
/// Admitted support body with concrete graph/library references.
pub type SupportTypeShapeV1 = ProjectedTypeShapeV1<TargetTypeRefV1>;
/// Stored support body with dense resource-local references.
pub type ResourceTypeShapeV1 = ProjectedTypeShapeV1<DefinitionIdV1>;
