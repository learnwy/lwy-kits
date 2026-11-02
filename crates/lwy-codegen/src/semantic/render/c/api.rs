//! C host initialization metadata accompanying the source artifacts.
use super::{context::*, names};
use crate::semantic::{symbol::*, validate::*};
use serde::{Deserialize, Serialize};
/// C host entry metadata. LOWER still resolves value operations through TypeSymbols.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CModuleApi {
    /// Exact metadata schema.
    pub schema: String,
    /// Generated module identity.
    pub module: String,
    /// Public header artifact path.
    pub header: String,
    /// Actual C record-field projection result declaration.
    pub presence_type: String,
    /// Atomic ordinary schema registration, absent for a token-only module.
    pub registration: Option<String>,
    /// Registered ordinary type identities; Json uses its supplied environment identity.
    pub value_types: Vec<CValueTypeApi>,
    /// LOWER-owned explicit native execution context; this emitter defines no runtime.
    pub execution_context: Option<String>,
    /// Native declarations and their generated non-consuming input validation.
    pub native_exports: Vec<CNativeExportApi>,
    /// Caller-owned codec metadata storage and its explicit closer.
    pub codec_bundles: Vec<CCodecBundleApi>,
}
/// Native declaration glue. Behavior bodies are supplied by LOWER.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CNativeExportApi {
    /// Exact caller-requested external C name.
    pub name: String,
    /// Actual generated non-consuming input validator.
    pub validate: String,
}
/// Actual registered Value identity for a concrete graph node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CValueTypeApi {
    /// Graph-local concrete type.
    pub ty: u32,
    /// Exact context-local public Value type identity.
    pub id: u64,
    /// Exact generated representation revision.
    pub revision: u64,
}
/// Storage/lifecycle metadata for all named codecs at one concrete root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CCodecBundleApi {
    /// Graph-local root, never inferred from a printed type name.
    pub root: u32,
    /// Actual generated bundle declaration.
    pub bundle_type: String,
    /// Explicit owned codec close entry.
    pub close: String,
}
/// Read and validate the emitter's host metadata from its returned artifact set.
pub fn c_module_api(rendered: &RenderedTypes) -> Result<CModuleApi, RenderRejected> {
    let mut files = rendered
        .files
        .iter()
        .filter(|f| f.kind == ArtifactKind::Manifest && f.path.ends_with(".c-api.json"));
    let file = files
        .next()
        .ok_or_else(|| mismatch(ValidationIssue::Symbol))?;
    if files.next().is_some() || names::digest(&file.bytes) != file.content {
        return Err(mismatch(ValidationIssue::Identity));
    }
    let api: CModuleApi =
        serde_json::from_slice(&file.bytes).map_err(|_| mismatch(ValidationIssue::Schema))?;
    if api.schema != "lwy.c.module.v1"
        || !crate::semantic::validate::valid_ident(&api.module)
        || !crate::semantic::validate::valid_ident(&api.presence_type)
        || !rendered
            .files
            .iter()
            .any(|f| f.kind == ArtifactKind::Header && f.path == api.header)
        || api
            .registration
            .iter()
            .any(|s| !crate::semantic::validate::valid_ident(s))
        || api.codec_bundles.iter().any(|c| {
            !crate::semantic::validate::valid_ident(&c.bundle_type)
                || !crate::semantic::validate::valid_ident(&c.close)
        })
    {
        return Err(mismatch(ValidationIssue::Symbol));
    }
    Ok(api)
}
