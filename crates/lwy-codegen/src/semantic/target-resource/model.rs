//! Complete versioned resource records, with no embedded self digest.
use super::*;
use crate::semantic::{
    codec_plan::*, graph::*, range_protocol::RangeProtocolBindingV1, request::*, symbol::*,
    target_types::*,
};
macro_rules! record {
    ($name:ident, $doc:literal; $($field:ident: $ty:ty => $help:literal),* $(,)?) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name { $(#[doc = $help] pub $field: $ty,)* }
    };
}
/// Declaration category and exact local generic binders or callable signature.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The closed public declaration DTO preserves its direct signature field and has explicit iterative disposal."
)]
pub enum DeclarationBodyV1 {
    /// A real type or trait declaration.
    Type {
        /// Local type binders and bounds.
        type_parameters: Vec<TypeParameterDecl>,
        /// Local evaluated-length binders.
        const_parameters: Vec<ConstParameterDecl>,
        /// Local codec-profile binders.
        codec_profile_parameters: Vec<String>,
    },
    /// A real callable declaration.
    Callable {
        /// Exact public signature.
        signature: DeclSignature,
    },
    /// Provenance identity only; never a callable/type/bound constructor.
    IdentityOnly,
}
record!(DeclarationBindingV1, "One total declaration binding.";
    symbol: RenderSymbolId => "Full exact declaration identity.",
    origin: OriginId => "Declaration provenance.",
    body: DeclarationBodyV1 => "Exact declaration category and binders."
);
record!(SupportTypeDefinitionV1, "One concrete admitted library support definition.";
    reference: TargetTypeRefV1 => "Must be the library variant.",
    origin: OriginId => "Support provenance.",
    derives: Vec<Derive> => "Exact requested capabilities.",
    shape: SupportTypeShapeV1 => "Complete shape including type and const arguments."
);
record!(TargetResourceInputsV1, "Finite authenticated metadata supplied by the caller.";
    declarations: Vec<DeclarationBindingV1> => "Total exact declaration bindings.",
    support_types: Vec<SupportTypeDefinitionV1> => "Exact concrete support closure."
);
/// A resource definition either refers to the carried request or owns a support body.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The accepted definition DTO owns the complete support body directly; its allocation and disposal are controlled by the resource owner."
)]
pub enum DefinitionBodyV1 {
    /// Call-scoped engine loan metadata; never a value or source graph node.
    InternalHasherBorrow {
        /// Exact zero-argument library reference.
        reference: TargetTypeRefV1,
        /// Genuine original declaration origin.
        origin: OriginId,
        /// Independently approved representation contract.
        representation_contract: Revision,
        /// Exact independently approved argument issuer.
        argument_issuer: HelperKeyV1,
    },
    /// One original node, stored in full in request.graph.
    RequestNode {
        /// Exact original request-local ID.
        type_id: TypeId,
    },
    /// Fully concrete finite support definition.
    LibraryInstance {
        /// Full library reference, including concrete type arguments.
        reference: TargetTypeRefV1,
        /// Support provenance.
        origin: OriginId,
        /// Exact capabilities.
        derives: Vec<Derive>,
        /// Complete finite body with resource-local references.
        shape: ResourceTypeShapeV1,
    },
}
record!(DefinitionV1, "One densely indexed definition.";
    id: DefinitionIdV1 => "Dense resource-local index.",
    body: DefinitionBodyV1 => "Full request or support definition."
);
record!(TypeMapEntryV1, "One exact source-ID to definition association.";
    type_id: TypeId => "Original request-local ID.",
    definition: DefinitionIdV1 => "Assigned resource-local index."
);
record!(ArtifactRefV1, "Integrity metadata for an explicit supplied artifact.";
    path: String => "Confined logical path.",
    kind: ArtifactKind => "Actual artifact category.",
    media_type: String => "Declared media type.",
    bytes: u64 => "Exact byte length.",
    content: Digest => "Exact SHA-256 of the artifact bytes.",
    origin_ids: Vec<OriginId> => "Referenced origin IDs."
);
/// Exact helper callable identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HelperKeyV1 {
    /// Public helper contract ID.
    pub contract_id: String,
    /// Exact contract revision.
    pub revision: Revision,
    /// Contract-local callable ID.
    pub symbol: String,
}
record!(HelperImportV1, "One actually selected public helper import.";
    key: HelperKeyV1 => "Exact helper identity.",
    declaration: DeclSignature => "Exact declared callable signature.",
    abi: Option<RenderAbiContract> => "Exact native ABI if applicable.",
    convention: TargetConventionV1 => "Target call convention.",
    package: PackageInstanceId => "Exact owning package content.",
    public_entry: String => "Explicit public package entry.",
    module: Vec<String> => "Ordered target module tokens.",
    name: String => "Actual target symbol token."
);
record!(SymbolBindingV1, "Actual emitted declaration span and dependencies.";
    target: EmittedSymbol => "Exact returned target symbol.",
    declaration_start: u64 => "Inclusive UTF-8 byte boundary.",
    declaration_end: u64 => "Exclusive UTF-8 byte boundary.",
    origin: OriginId => "Declaration provenance.",
    helpers: Vec<HelperKeyV1> => "Exact helper callable closure."
);
record!(OperationLinkV1, "Request operation to definition/symbol/codec association.";
    operation: u32 => "Original API operation array index.",
    definition: DefinitionIdV1 => "Definition for that operation's request TypeId.",
    codec_identity: Option<CodecIdentity> => "Required exactly for codec roles.",
    symbol: u32 => "Final symbol-binding table index."
);
record!(CodecSourceNodeV1, "Exact source-to-schema association.";
    type_id: TypeId => "Original request TypeId.",
    schema_id: SchemaId => "Descriptor-local schema ID."
);
record!(RangeSchemaSupportV1, "Accepted appended Range schema allocation.";
    range: TypeId => "Original concrete Range TypeId.",
    wire: SchemaId => "Appended private wire record.",
    r#bool: SchemaId => "Appended Bool scalar.",
    u64: SchemaId => "Appended UInt64 scalar."
);
record!(CodecProjectionV1, "Complete finite plan for one request codec.";
    request_index: u32 => "Original request codec index.",
    root: TypeId => "Original request codec root.",
    identity: CodecIdentity => "Exact explicitly selected codec identity.",
    descriptor: SchemaDescriptor => "Complete finite schema.",
    source_nodes: Vec<CodecSourceNodeV1> => "Exact per-root source/schema map.",
    range_support: Vec<RangeSchemaSupportV1> => "Exact accepted appended Range allocation."
);
record!(TargetResourceProjectionV1, "Explicit missing structural projection; never a source capability.";
    binding: TargetRequestBindingV1 => "Exact request and original inputs.",
    declarations: Vec<DeclarationBindingV1> => "Total declaration closure.",
    definitions: Vec<DefinitionV1> => "Complete dense definition closure.",
    type_map: Vec<TypeMapEntryV1> => "Total original-TypeId mapping.",
    layouts: Vec<FrameLayoutV1> => "Exact concrete frame layouts.",
    operation_links: Vec<OperationLinkV1> => "Exact operation associations.",
    symbol_bindings: Vec<SymbolBindingV1> => "Exact actual declaration spans.",
    helper_imports: Vec<HelperImportV1> => "Exact actual admitted imports.",
    codec_projections: Vec<CodecProjectionV1> => "Exact per-root schema maps.",
    range_bindings: Vec<RangeProtocolBindingV1> => "Exact accepted concrete Range bindings.",
    range_companion: Option<String> => "Existing unchanged Range companion artifact path."
);
record!(TargetTypeResourceV1, "Complete closed structural metadata for one request instance.";
    schema: String => "Must be lwy.target-type-resource.",
    major: u32 => "Must be one.",
    minor: u32 => "Zero for value-only resources; one for admitted non-value Hash support.",
    binding: TargetRequestBindingV1 => "Exact host-issued request/input agreement.",
    request: TypeEmissionRequest => "Complete original request DTO.",
    declarations: Vec<DeclarationBindingV1> => "Total declaration closure.",
    definitions: Vec<DefinitionV1> => "Complete finite type closure.",
    type_map: Vec<TypeMapEntryV1> => "Exact source-ID bijection to request prefix.",
    api: TargetTypeApiV1 => "Exact in-memory API encoding.",
    layouts: Vec<FrameLayoutV1> => "Exact frame layouts.",
    type_symbols: Vec<TypeSymbol> => "Original actual emitted type symbols.",
    alias_symbols: Vec<AliasSymbol> => "Original actual alias bindings.",
    operation_links: Vec<OperationLinkV1> => "Exact operation associations.",
    symbol_bindings: Vec<SymbolBindingV1> => "Actual declaration spans.",
    helper_imports: Vec<HelperImportV1> => "Explicit supplied helper imports.",
    helper_requirements: Vec<HelperRequirement> => "Checked combined helper closure.",
    codec_projections: Vec<CodecProjectionV1> => "Complete exact per-root codec plans.",
    range_bindings: Vec<RangeProtocolBindingV1> => "Exact accepted Range bindings.",
    range_companion: Option<String> => "Unchanged accepted Range companion path.",
    artifacts: Vec<ArtifactRefV1> => "Every other artifact exactly once; excludes this resource.",
    origins: OriginTable => "Complete actual generated provenance."
);
