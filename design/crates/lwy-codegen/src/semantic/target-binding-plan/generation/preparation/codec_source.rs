//! Original source calls may use native Codec dependencies through the body conversion ABI.
use super::*;

impl PreparedTargetBindingV1<'_> {
    /// Check one source encode/decode call against a selected native dependency.
    /// The caller supplies the original guarded source operation, independently of
    /// target factory selection, and must retain the body's conversion/load joins.
    /// Success does not admit a native factory or erase the source Result owner.
    pub fn validate_codec_dynamic_source_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV2<'_>,
        source: &BindingOperationInputV1<'_>,
        native: &CodecImplementationBindingV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        self.types.with_checked_metadata(
            owner,
            |request, closure, layouts, k| {
                let inputs = SemanticInputs {
                    facts: *self.context.facts,
                    view: Metadata {
                        request,
                        declarations: &closure.declarations,
                        definitions: &closure.definitions,
                        type_map: &closure.type_map,
                        layouts,
                        origins: Origins::new(&request.origins),
                    },
                    final_input: None,
                };
                super::codec::source_abi(body, &inputs, self.context.binding, k)?;
                if !k.contains(&body.codec_runtime.bindings, native)? {
                    return Err(R::MissingReference.into());
                }
                super::super::super::codec_runtime::source_native_pair(source, native, &inputs, k)
            },
            super::super::super::error::rejected,
        )
    }
}
