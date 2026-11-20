//! Borrow checked tables from their actual preparation or admitted-resource owner.
use super::super::*;
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{request::*, target_resource::*, target_types::*};
mod origins;
pub(in crate::semantic::target_binding_plan) use origins::Origins;
pub(in crate::semantic::target_binding_plan) struct Metadata<'a> {
    pub request: &'a TypeEmissionRequest,
    pub declarations: &'a [DeclarationBindingV1],
    pub definitions: &'a [DefinitionV1],
    pub type_map: &'a [TypeMapEntryV1],
    pub layouts: &'a [FrameLayoutV1],
    pub origins: Origins<'a>,
}
pub(in crate::semantic::target_binding_plan) struct SemanticInputs<'a> {
    pub facts: TargetBindingPreInputsV1<'a>,
    pub view: Metadata<'a>,
    pub final_input: Option<&'a TargetBindingInputsV1<'a>>,
}
impl<'a> std::ops::Deref for SemanticInputs<'a> {
    type Target = TargetBindingPreInputsV1<'a>;
    fn deref(&self) -> &Self::Target {
        &self.facts
    }
}
impl<'a> SemanticInputs<'a> {
    pub fn from_final(input: &'a TargetBindingInputsV1<'a>) -> Self {
        let resource = input.resource.admitted_data();
        let facts = TargetBindingPreInputsV1 {
            contract: input.contract,
            binding: input.binding,
            library: input.library,
            bundle_content: input.bundle_content,
            builtins: input.builtins,
            constructors: input.constructors,
            native_events: input.native_events,
            index: input.index,
            catalogue_leaves: input.catalogue_leaves,
            grammar_leaves: input.grammar_leaves,
            resources: input.resources,
            operations: input.operations,
            declarations: input.declarations,
            types: input.types,
            scalars: input.scalars,
            array: input.array,
            result: input.result,
            size_error: input.size_error,
            name_limits: input.name_limits,
            package: input.package,
            helpers: input.helpers,
            finite_helpers: input.finite_helpers,
            occupied: input.occupied,
            dependency_artifacts: input.artifacts,
        };
        Self {
            facts,
            view: Metadata {
                request: &resource.request,
                declarations: &resource.declarations,
                definitions: &resource.definitions,
                type_map: &resource.type_map,
                layouts: &resource.layouts,
                origins: Origins::new(&resource.origins),
            },
            final_input: Some(input),
        }
    }
    pub fn artifact(
        &self,
        reference: &ArtifactRefV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), TargetBindingReadErrorV1> {
        if let Some(final_input) = self.final_input {
            return super::super::associations::artifact(reference, final_input, k);
        }
        k.path(&reference.path)?;
        let bytes = self
            .dependency_artifacts
            .get(&reference.path)
            .ok_or(TargetResourceReadErrorV1::Integrity)?;
        let hash = k
            .digest(bytes)
            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
        if bytes.len() as u64 != reference.bytes || !k.equal(&hash, &reference.content)? {
            return Err(TargetResourceReadErrorV1::Integrity.into());
        }
        Ok(())
    }
}
