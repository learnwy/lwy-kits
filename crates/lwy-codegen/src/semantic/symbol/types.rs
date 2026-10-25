//! Public value types for this boundary.
use crate::semantic::{graph::*, request::OriginTable};
/// Role of a generated type-associated symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SymbolRole {
    /// Generated type declaration.
    Type,
    /// Value or case constructor.
    Constructor,
    /// Field or payload accessor.
    Accessor,
    /// Ordinary value clone/retain operation.
    Clone,
    /// Ordinary value release operation.
    Release,
    /// Codec encoder.
    CodecEncode,
    /// Codec decoder.
    CodecDecode,
    /// Codec schema descriptor.
    CodecSchema,
    /// Codec wire identity.
    CodecIdentity,
}
/// A graph-local type/role/member key. Consumers request keys instead of guessing names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SymbolKey {
    /// Concrete graph-local type.
    pub ty: TypeId,
    /// Required operation role.
    pub role: SymbolRole,
    /// Optional semantic field/case identifier.
    pub member: Option<String>,
}
/// A generated artifact symbol, distinct from an imported native symbol.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EmittedSymbol {
    /// Nonempty target module components.
    pub module: Vec<String>,
    /// Target symbol token.
    pub name: String,
    /// Confined artifact path.
    pub artifact: String,
}
/// One actual emitter symbol binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeSymbol {
    /// Graph/role/member identity.
    pub key: SymbolKey,
    /// Actual generated target location.
    pub target: EmittedSymbol,
}
/// Alias binding retaining the alias name independently of its underlying TypeId.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasSymbol {
    /// Alias declaration identity.
    pub symbol: RenderSymbolId,
    /// Shared underlying type.
    pub target: TypeId,
    /// Actual generated alias location.
    pub emitted: EmittedSymbol,
}
/// A source artifact supplied by a real emitter, never constructed by structural validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactFile {
    /// Confined relative path.
    pub path: String,
    /// Content category.
    pub kind: ArtifactKind,
    /// Complete artifact bytes.
    pub bytes: Vec<u8>,
    /// Exact SHA-256 identity, verified by the artifact assembly owner.
    pub content: Digest,
    /// Media type.
    pub media_type: String,
    /// Referenced provenance IDs.
    pub origin_ids: Vec<OriginId>,
}
/// Generated artifact content categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactKind {
    /// Target language source.
    TargetSource,
    /// Native header.
    Header,
    /// Package/build manifest.
    Manifest,
    /// Origin table.
    OriginMap,
    /// Documentation.
    Documentation,
    /// Bundled resource.
    Resource,
    /// License/attribution notice.
    Notice,
}
/// Actual renderer result envelope. Only concrete target emitters produce these values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedTypes {
    /// Complete generated files.
    pub files: Vec<ArtifactFile>,
    /// Actual generated type/operation symbols.
    pub symbols: Vec<TypeSymbol>,
    /// Actual exported transparent aliases.
    pub alias_symbols: Vec<AliasSymbol>,
    /// Exact helper import requirements.
    pub helper_requirements: Vec<crate::semantic::request::HelperRequirement>,
    /// Generated origin mapping supplied by the emitter.
    pub origins: OriginTable,
}
