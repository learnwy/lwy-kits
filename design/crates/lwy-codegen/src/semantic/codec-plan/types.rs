//! Public value types for this boundary.
use super::schema::SchemaDescriptor;
use crate::semantic::{graph::*, request::NewtypeConversion};
/// Explicit owner-assigned wire identity, never derived from a hash or native name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CodecIdentity {
    /// Source edition.
    pub edition: String,
    /// Owning package identity.
    pub package: String,
    /// Owning module identity.
    pub module: String,
    /// Declared root name.
    pub root_type: String,
    /// Exact selected profile.
    pub profile: CodecProfile,
    /// Positive schema version.
    pub schema_version: u32,
}
/// A named requested codec with authored module-private newtype conversions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecRequest {
    /// Graph-local codec root.
    pub root: TypeId,
    /// Owner-declared identity.
    pub identity: CodecIdentity,
    /// Explicit validated-factory conversion identities.
    pub newtype_conversions: Vec<NewtypeConversion>,
}
/// Validated schema projection for an actual emitter/runtime consumer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecPlan {
    /// Concrete root.
    pub root: TypeId,
    /// Owner-declared wire identity.
    pub identity: CodecIdentity,
    /// Complete finite schema; recursion is through descriptor-local IDs.
    pub schema: SchemaDescriptor,
    /// Required authored factory conversions, retaining module privacy.
    pub newtype_conversions: Vec<NewtypeConversion>,
}
