//! Versioned helper metadata; no numeric provider ABI is frozen here.
use super::{DeclSignature, RenderAbiContract};
use crate::semantic::graph::{RenderSymbolId, Revision};
/// Finite source-level effect identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OperationRef {
    /// ASCII interface ID.
    pub interface_id: String,
    /// Positive operation interface version.
    pub version: u32,
    /// Semantic operation identifier.
    pub operation: String,
}
/// Exact symbols required from one helper contract.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HelperRequirement {
    /// Public helper contract identity.
    pub contract_id: String,
    /// Exact helper revision, including content.
    pub revision: Revision,
    /// Nonempty unique required symbol IDs.
    pub symbols: Vec<String>,
}
/// A public helper callable declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelperSymbol {
    /// Contract-local public symbol identity.
    pub id: String,
    /// Source-neutral declaration signature.
    pub signature: DeclSignature,
    /// Native ABI when applicable.
    pub abi: Option<RenderAbiContract>,
}
/// Pure helper declaration metadata, never an APP implementation dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelperContract {
    /// Public contract identity.
    pub id: String,
    /// Exact contract revision.
    pub revision: Revision,
    /// Public import entry metadata.
    pub public_entry: String,
    /// Nonempty unique public callable declarations.
    pub symbols: Vec<HelperSymbol>,
    /// Exact algorithm identity.
    pub algorithm_revision: Revision,
    /// Exact supporting data identities.
    pub data_revisions: Vec<Revision>,
    /// Nonempty catalogue identities supplied by the trusted adapter.
    pub catalogue_leaves: Vec<String>,
    /// Exact transitive requirements; cycles are rejected.
    pub transitive: Vec<HelperRequirement>,
}
/// Authored conversion within a newtype's defining module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewtypeConversion {
    /// Concrete private newtype node.
    pub ty: crate::semantic::graph::TypeId,
    /// Authored encoder function identity.
    pub to_wire: RenderSymbolId,
    /// Authored validating decoder function identity.
    pub from_wire: RenderSymbolId,
}
