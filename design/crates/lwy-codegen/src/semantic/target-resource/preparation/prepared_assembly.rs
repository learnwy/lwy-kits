//! Nonpublishing assembly bridge retaining the actual validated resource and bytes.
mod codec;
mod frame_layout;
mod prepare;
use super::super::{wire::Cleanup, *};
use crate::semantic::symbol::RenderedTypes;
use crate::semantic::{render_control::*, request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
pub use codec::prepare_target_types_codec_with_work_v2;
pub use prepare::prepare_target_types_with_work_v1;
pub(in crate::semantic::target_resource) use prepare::{AssemblyChecks, prepare_types};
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
    artifacts: TypeOutputStorage,
    resource: ResolvedTargetTypeResourceV1,
    codec_runtime: Option<super::super::codec::codec_runtime::CodecPayload>,
    expected_codecs: Vec<CodecProjectionV1>,
    resource_artifact: ArtifactRefV1,
    identity: WorkIdentity,
    binding_plan: Option<BindingPlanOrigin>,
    projection_metadata: Option<super::prepared_view::ProjectionMetadataOrigin>,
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
/// One independently admitted resource and its exact moved artifact store.
pub(in crate::semantic) struct VerifiedAssemblyArtifacts<'a> {
    resource: &'a ResolvedTargetTypeResourceV1,
    artifacts: &'a dyn TargetArtifactBytesV1,
}
impl VerifiedAssemblyArtifacts<'_> {
    pub(in crate::semantic) fn matches(
        &self,
        resource: &ResolvedTargetTypeResourceV1,
        artifacts: &dyn TargetArtifactBytesV1,
    ) -> bool {
        std::ptr::eq(self.resource, resource) && std::ptr::addr_eq(self.artifacts, artifacts)
    }
}

impl PreparedTargetTypesV1 {
    /// Canonical bytes of the independently planned and verified original Codec projection.
    pub fn codec_projection_key_with_work(
        &self,
        request_index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        let projection = self.codec_projection_with_work(request_index, owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| k.key(projection),
            super::super::assembly::admission::source::mapped,
        )
    }
    /// Check original identity before exposing any provisional data.
    pub fn read_with_work<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesViewV1<'s>, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.unit()?;
        owner.poll()?;
        Ok(PreparedTargetTypesViewV1 {
            types: self.artifacts.types(),
            resource: &self.resource,
            resource_artifact: &self.resource_artifact,
            artifacts: &self.artifacts,
        })
    }

    pub(in crate::semantic) fn share_output(
        &self,
        k: &mut super::super::kernel::Kernel<'_, '_>,
    ) -> Result<Option<SharedTypeOutput>, E> {
        self.artifacts.share(k)
    }

    pub(in crate::semantic) fn shares_output(&self, output: &SharedTypeOutput) -> bool {
        self.artifacts.shares(output)
    }

    pub(in crate::semantic) fn has_binding_plan_origin(
        &self,
        expected: &BindingPlanOrigin,
    ) -> bool {
        self.binding_plan
            .as_ref()
            .is_some_and(|actual| actual.same(expected))
    }

    pub(in crate::semantic) fn has_prepared_projection_metadata(
        &self,
        inputs: &PreparedTargetTypeInputsV1<'_>,
    ) -> bool {
        self.projection_metadata.as_ref().is_some_and(|origin| {
            inputs
                .projection_metadata
                .as_ref()
                .is_some_and(|expected| origin.same(expected))
        })
    }

    /// The retained metadata join used this original request and declaration
    /// closure. Independent resource admission checked every request origin
    /// against the unique entry in the actual rendered origin table.
    pub(in crate::semantic) fn admitted_projection_source<'s>(
        &'s self,
        request: &TypeEmissionRequest,
        source: PreparedProjectionSource<'s>,
    ) -> Option<AdmittedProjectionSource<'s>> {
        source.admit(request, self.projection_metadata.as_ref()?, &self.resource)
    }

    /// The ordinary encoder admitted the candidate bytes before assembly moved
    /// the same files into shared storage. Borrow only this exact resource/store.
    pub(in crate::semantic) fn verified_owned_artifacts(
        &self,
        resource: &ResolvedTargetTypeResourceV1,
        artifacts: &dyn TargetArtifactBytesV1,
    ) -> Option<VerifiedAssemblyArtifacts<'_>> {
        if self.codec_runtime.is_some()
            || !matches!(&self.artifacts, TypeOutputStorage::Shared(_))
            || !std::ptr::eq(&self.resource, resource)
            || !std::ptr::addr_eq(&self.artifacts as &dyn TargetArtifactBytesV1, artifacts)
        {
            return None;
        }
        Some(VerifiedAssemblyArtifacts {
            resource: &self.resource,
            artifacts: &self.artifacts,
        })
    }

    /// Borrow the independently admitted original projection under its live work owner.
    pub fn codec_projection_with_work<'s>(
        &'s self,
        request_index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s CodecProjectionV1, SourceTypeRenderErrorV1> {
        let view = self.read_with_work(owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                let selected = request
                    .codecs
                    .get(request_index)
                    .ok_or(E::MissingReference)?;
                let index = u32::try_from(request_index).map_err(|_| E::Limit)?;
                let admitted = k
                    .find(
                        &view.resource.admitted_data().codec_projections,
                        &index,
                        |codec| &codec.request_index,
                    )?
                    .ok_or(E::MissingReference)?;
                let projection = self
                    .expected_codecs
                    .get(request_index)
                    .ok_or(E::MissingReference)?;
                if projection.root != selected.root
                    || projection.request_index != index
                    || !k.equal(&projection.identity, &selected.identity)?
                    || !k.equal(projection, admitted)?
                {
                    return Err(E::ProjectionMismatch);
                }
                Ok(projection)
            },
            super::super::assembly::admission::source::mapped,
        )
    }

    /// Borrow the seven independently admitted operations for one exact original selection.
    /// This is structural evidence; actual compiled-code ownership is a separate obligation.
    pub fn codec_operations_with_work<'s>(
        &'s self,
        request_index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<[&'s TypeOperationV1; 7], SourceTypeRenderErrorV1> {
        let view = self.read_with_work(owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                let selected = request
                    .codecs
                    .get(request_index)
                    .ok_or(E::MissingReference)?;
                let index = u32::try_from(request_index).map_err(|_| E::Limit)?;
                let data = view.resource.admitted_data();
                let projection = k
                    .find(&data.codec_projections, &index, |codec| {
                        &codec.request_index
                    })?
                    .ok_or(E::MissingReference)?;
                if projection.root != selected.root
                    || !k.equal(&projection.identity, &selected.identity)?
                {
                    return Err(E::ProjectionMismatch);
                }
                let mut found: [Option<&TypeOperationV1>; 7] = [None; 7];
                for link in &data.operation_links {
                    k.unit()?;
                    let operation = data
                        .api
                        .operations
                        .get(link.operation as usize)
                        .ok_or(E::MissingReference)?;
                    if operation.type_id != selected.root {
                        continue;
                    }
                    let Some(identity) = &link.codec_identity else {
                        continue;
                    };
                    if !k.equal(identity, &selected.identity)? {
                        continue;
                    }
                    let slot = match operation.role {
                        ValueOperationRoleV1::CodecValue => 0,
                        ValueOperationRoleV1::CodecEncode => 1,
                        ValueOperationRoleV1::CodecDecode => 2,
                        ValueOperationRoleV1::CodecToJson => 3,
                        ValueOperationRoleV1::CodecFromJson => 4,
                        ValueOperationRoleV1::CodecSchema => 5,
                        ValueOperationRoleV1::CodecIdentity => 6,
                        _ => continue,
                    };
                    if found[slot].replace(operation).is_some() {
                        return Err(E::DuplicateKey);
                    }
                }
                let [
                    Some(value),
                    Some(encode),
                    Some(decode),
                    Some(to_json),
                    Some(from_json),
                    Some(schema),
                    Some(identity),
                ] = found
                else {
                    return Err(E::MissingReference);
                };
                Ok([value, encode, decode, to_json, from_json, schema, identity])
            },
            super::super::assembly::admission::source::mapped,
        )
    }

    /// Resolve one original request codec's admitted operation under the same work owner.
    /// The returned operation is structural metadata, not a source or execution capability.
    pub fn codec_operation_with_work<'s>(
        &'s self,
        request_index: usize,
        role: ValueOperationRoleV1,
        member: Option<&str>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'s TypeOperationV1, SourceTypeRenderErrorV1> {
        let view = self.read_with_work(owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                if !role.is_codec() {
                    return Err(E::ProjectionMismatch);
                }
                let selected = request
                    .codecs
                    .get(request_index)
                    .ok_or(E::MissingReference)?;
                let index = u32::try_from(request_index).map_err(|_| E::Limit)?;
                let data = view.resource.admitted_data();
                let projection = k
                    .find(&data.codec_projections, &index, |codec| {
                        &codec.request_index
                    })?
                    .ok_or(E::MissingReference)?;
                if projection.root != selected.root
                    || !k.equal(&projection.identity, &selected.identity)?
                {
                    return Err(E::ProjectionMismatch);
                }
                let mut found = None;
                for link in &data.operation_links {
                    k.unit()?;
                    let operation = data
                        .api
                        .operations
                        .get(link.operation as usize)
                        .ok_or(E::MissingReference)?;
                    let same_member = match (operation.member.as_deref(), member) {
                        (Some(a), Some(b)) => k.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq(),
                        (None, None) => true,
                        _ => false,
                    };
                    let same_identity = match &link.codec_identity {
                        Some(identity) => k.equal(identity, &selected.identity)?,
                        None => false,
                    };
                    if operation.type_id == selected.root
                        && operation.role == role
                        && same_member
                        && same_identity
                    {
                        if found.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        found = Some(operation);
                    }
                }
                found.ok_or(E::MissingReference)
            },
            super::super::assembly::admission::source::mapped,
        )
    }
}
