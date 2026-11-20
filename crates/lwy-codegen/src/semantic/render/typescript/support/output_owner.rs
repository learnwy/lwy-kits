//! Provisional output metadata always has a pre-reserved iterative disposal owner.
use super::artifacts::copy_artifact;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::RenderedTypes,
    target_resource::{
        SourceTargetWorkV1, TargetResourceProjectionV1, TargetResourceReadErrorV1 as E,
        wire::closed_wire::*,
    },
    target_types::TargetTypesV1,
    validate::*,
};
pub(in crate::semantic::render::typescript) struct OutputOwner {
    types: Option<TargetTypesV1>,
    projection: Option<TargetResourceProjectionV1>,
    cleanup: Cleanup,
}
impl Drop for OutputOwner {
    fn drop(&mut self) {
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
            drop(types.rendered);
        }
        self.projection.take().discard(&mut self.cleanup);
    }
}
fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
impl OutputOwner {
    /// Retain actual emitter metadata, never a plan-derived expected declaration.
    /// The caller retains its own staging owners until this copy has completed.
    pub(in crate::semantic::render::typescript) fn retain(
        types: &TargetTypesV1,
        projection: &TargetResourceProjectionV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let request = owner.request();
        let mut result = owner.with_wire(
            request,
            |k| {
                let bytes = k
                    .key(&types.api)?
                    .len()
                    .checked_add(k.key(projection)?.len())
                    .and_then(|n| n.checked_mul(2))
                    .ok_or(E::Limit)?;
                k.admit_items(bytes as u64).map_err(|_| E::Limit)?;
                let cleanup = Cleanup::new(bytes)?;
                let mut result = OutputOwner {
                    types: None,
                    projection: None,
                    cleanup,
                };
                result.projection = Some(k.copy(projection)?);
                Ok(result)
            },
            rejected,
        )?;
        owner.admit_items(types.rendered.files.len() as u64)?;
        let mut files = Vec::new();
        if files.try_reserve_exact(types.rendered.files.len()).is_err() {
            return owner.reject(rejected(E::Limit));
        }
        for file in &types.rendered.files {
            owner.unit()?;
            files.push(copy_artifact(file, owner)?);
        }
        owner.with_wire(
            request,
            |k| {
                let rendered = RenderedTypes {
                    files,
                    symbols: k.copy(&types.rendered.symbols)?,
                    alias_symbols: k.copy(&types.rendered.alias_symbols)?,
                    helper_requirements: k.copy(&types.rendered.helper_requirements)?,
                    origins: k.copy(&types.rendered.origins)?,
                };
                // API is the sole recursive field and is copied last, immediately
                // adopted by result without another fallible stage or control poll.
                let api = k.copy(&types.api)?;
                result.types = Some(TargetTypesV1 { rendered, api });
                Ok(())
            },
            rejected,
        )?;
        owner.poll()?;
        Ok(result)
    }
    pub(in crate::semantic::render::typescript) fn read(
        &self,
    ) -> (&TargetTypesV1, &TargetResourceProjectionV1) {
        (
            self.types.as_ref().expect("retained actual output"),
            self.projection
                .as_ref()
                .expect("retained actual projection"),
        )
    }
}
