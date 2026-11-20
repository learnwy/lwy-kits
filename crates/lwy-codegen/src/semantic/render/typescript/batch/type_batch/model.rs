//! Type declarations, transparent aliases and provenance share actual emitted spans.
use super::super::super::{
    names::GraphName, representation::TypeIr, text::*, type_text::StorageNames,
};
use crate::semantic::{graph::*, request::*, symbol::*, target_resource::SymbolBindingV1};
pub(in crate::semantic::render::typescript) struct AliasPlan<'a> {
    pub source: &'a TypeAlias,
    pub local: &'a str,
}
pub(in crate::semantic::render::typescript) struct TypeBatchInput<'a> {
    pub path: &'a String,
    pub module: &'a Vec<String>,
    pub types: &'a [&'a TypeIr<'a>],
    pub names: &'a [GraphName],
    pub aliases: &'a [AliasPlan<'a>],
    pub ports: &'a StorageNames<'a>,
    pub imports: &'a [TypeScriptTokenV1<'a>],
    pub glue_origin: OriginId,
}
pub(in crate::semantic::render::typescript) struct TypeBatch {
    pub file: ArtifactFile,
    pub symbols: Vec<TypeSymbol>,
    pub aliases: Vec<AliasSymbol>,
    pub bindings: Vec<SymbolBindingV1>,
    pub mappings: Vec<GeneratedMapping>,
}
