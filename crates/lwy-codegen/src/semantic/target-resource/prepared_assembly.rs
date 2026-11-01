//! Nonpublishing assembly bridge retaining the actual validated resource and bytes.
use super::{
    assembly::RetainedAssembly,
    wire::{Cleanup, Wire},
    *,
};
use crate::semantic::symbol::RenderedTypes;
use crate::semantic::{render_control::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
/// Shared structural assembly inputs, independent of any source control wrapper.
pub struct TargetTypeAssemblyOptionsV1<'a> {
    /// Exact package, helper and frame options.
    pub structural: &'a TargetRenderOptionsV1,
    /// Original request/input binding.
    pub binding: &'a TargetRequestBindingV1,
    /// Complete finite declaration and support inputs.
    pub resource_inputs: &'a TargetResourceInputsV1,
    /// Independently approved, call-scoped non-value support selection.
    pub internal_hasher: Option<&'a InternalHasherSupportInputsV1<'a>>,
}
/// Owned provisional output; every read requires its original work owner.
pub struct PreparedTargetTypesV1 {
    artifacts: PreparedArtifacts,
    resource: ResolvedTargetTypeResourceV1,
    resource_artifact: ArtifactRefV1,
    identity: WorkIdentity,
    cleanup: Cleanup,
}
/// Borrowed final-admission inputs; no output is published by this view.
pub struct PreparedTargetTypesViewV1<'a> {
    /// Actual output including the resource file.
    pub types: &'a TargetTypesV1,
    /// Actual fully validated resource, retained before legacy assembly discards it.
    pub resource: &'a ResolvedTargetTypeResourceV1,
    /// Integrity metadata for that exact resource artifact.
    pub resource_artifact: &'a ArtifactRefV1,
    /// Finite owned bytes only; no filesystem or package discovery.
    pub artifacts: &'a dyn TargetArtifactBytesV1,
}
impl PreparedTargetTypesV1 {
    /// Check original identity before exposing any provisional data.
    pub fn read_with_work<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesViewV1<'s>, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.unit()?;
        owner.poll()?;
        Ok(PreparedTargetTypesViewV1 {
            types: self.artifacts.types.as_ref().expect("live prepared output"),
            resource: &self.resource,
            resource_artifact: &self.resource_artifact,
            artifacts: &self.artifacts,
        })
    }
}
struct PreparedArtifacts {
    types: Option<TargetTypesV1>,
}
impl TargetArtifactBytesV1 for PreparedArtifacts {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.types
            .as_ref()?
            .rendered
            .files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}
impl Drop for PreparedTargetTypesV1 {
    fn drop(&mut self) {
        if let Some(types) = self.artifacts.types.take() {
            types.api.discard(&mut self.cleanup);
            drop(types.rendered);
        }
    }
}
/// Assemble once under the original meter, retaining resource and artifact ownership.
/// This performs full final resource admission; it does not publish a bound result.
pub fn prepare_target_types_with_work_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    // Check every supplied definition before its metadata participates in assembly.
    // This common pre-view is disposed before final resource validation, under the
    // same owner; no output or fresh budget is created between the two stages.
    let view = super::prepare_target_type_view_with_work_v1(request, options, validation, owner)?;
    drop(view);
    let identity = owner.bind_identity()?;
    let range = owner.range_inputs()?;
    let source_binding = owner.range.map(|range| range.binding());
    owner.with_wire(
        request,
        |k| {
            let RetainedAssembly { files, resource } = super::assembly::prepare(
                request,
                types,
                projection,
                options,
                validation,
                super::assembly::AssemblyRange {
                    inputs: range,
                    source_binding,
                },
                k,
            )?;
            let file = files.last().ok_or(E::Integrity)?;
            let capacity = file.bytes.len().checked_mul(2).ok_or(E::Limit)?;
            k.work.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            let cleanup = Cleanup::new(capacity)?;
            let resource_artifact = ArtifactRefV1 {
                path: k.copy(&file.path)?,
                kind: file.kind,
                media_type: k.copy(&file.media_type)?,
                bytes: file.bytes.len() as u64,
                content: k.copy(&file.content)?,
                origin_ids: k.copy(&file.origin_ids)?,
            };
            let mut result = PreparedTargetTypesV1 {
                artifacts: PreparedArtifacts { types: None },
                resource,
                resource_artifact,
                identity,
                cleanup,
            };
            let data = result.resource.admitted_data();
            result.artifacts.types = Some(TargetTypesV1 {
                rendered: RenderedTypes {
                    files,
                    symbols: k.copy(&data.type_symbols)?,
                    alias_symbols: k.copy(&data.alias_symbols)?,
                    helper_requirements: k.copy(&data.helper_requirements)?,
                    origins: k.copy(&data.origins)?,
                },
                api: k.copy(&data.api)?,
            });
            Ok(result)
        },
        super::source::mapped,
    )
}
