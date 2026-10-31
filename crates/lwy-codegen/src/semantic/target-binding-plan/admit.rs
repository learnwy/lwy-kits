//! Bounded canonical encoding and final independent admission of the sibling product.
use super::diagnostics::Context;
use super::{owner::Owned, *};
use crate::semantic::{
    graph::*,
    render_control::*,
    request::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as R, closed_wire::*},
};
use TargetBindingReadErrorV1 as E;
const MEDIA: &str = "application/vnd.lwy.target-binding-plan+json";
fn bounds(limits: &RenderLimits) -> Result<(), E> {
    if limits.steps == 0
        || limits.artifact_bytes == 0
        || limits.artifact_files == 0
        || limits.type_nodes == 0
    {
        return Err(R::Limit.into());
    }
    Ok(())
}
fn tightened(
    limits: &RenderLimits,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    bounds(limits)?;
    let own = &inputs.resource.admitted_data().request.limits;
    k.limit_bytes(limits.artifact_bytes.min(own.artifact_bytes));
    k.tighten_steps(limits.steps.min(own.steps))
        .map_err(|_| R::Limit)?;
    if inputs.resource.admitted_data().definitions.len() as u64
        > limits.type_nodes.min(own.type_nodes)
    {
        return Err(R::Limit.into());
    }
    Ok(())
}
fn resource(inputs: &TargetBindingInputsV1<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let actual = k.key(inputs.resource.admitted_data())?;
    let digest = k.digest(&actual).map_err(|_| R::Limit)?;
    if actual.len() as u64 != inputs.resource_artifact.bytes
        || !k.equal(&digest, &inputs.resource_artifact.content)?
    {
        return Err(R::Integrity.into());
    }
    Ok(())
}
fn total(
    bytes: &[u8],
    path: &str,
    limits: &RenderLimits,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let r = inputs.resource.admitted_data();
    let mut count = 1usize;
    let mut length = inputs.resource_artifact.bytes;
    let mut indexed = false;
    for a in &r.artifacts {
        k.unit()?;
        count = count.checked_add(1).ok_or(R::Limit)?;
        length = length.checked_add(a.bytes).ok_or(R::Limit)?;
        if super::syntax::same(&a.path, path, k)? {
            let digest = k.digest(bytes).map_err(|_| R::Limit)?;
            if indexed || a.bytes != bytes.len() as u64 || !k.equal(&digest, &a.content)? {
                return Err(R::Integrity.into());
            }
            indexed = true;
        }
    }
    if !indexed {
        count = count.checked_add(1).ok_or(R::Limit)?;
        length = length.checked_add(bytes.len() as u64).ok_or(R::Limit)?;
    }
    if count > limits.artifact_files.min(r.request.limits.artifact_files) as usize
        || length > k.byte_limit()
    {
        return Err(R::Limit.into());
    }
    Ok(())
}
fn request_matches(
    request: &TypeEmissionRequest,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let r = &inputs.resource.admitted_data().request;
    if !k.equal(&request.dialect, &r.dialect)?
        || !k.equal(&request.graph.schema, &r.graph.schema)?
        || request.graph.major != r.graph.major
        || request.graph.minor != r.graph.minor
        || !k.equal(&request.graph.semantics, &r.graph.semantics)?
        || !k.equal(&request.graph.roots, &r.graph.roots)?
        || !k.equal(&request.graph.aliases, &r.graph.aliases)?
        || !k.equal(&request.native_exports, &r.native_exports)?
        || !k.equal(&request.codecs, &r.codecs)?
        || !k.equal(&request.origins, &r.origins)?
        || !k.equal(&request.limits, &r.limits)?
    {
        return Err(R::RequestMismatch.into());
    }
    super::validate::keyed_equal(&request.graph.nodes, &r.graph.nodes, |n| &n.id, k)?;
    super::validate::keyed_equal(&request.module_names, &r.module_names, |m| &m.module, k)?;
    super::validate::keyed_equal(&request.helper_contracts, &r.helper_contracts, |h| &h.id, k)?;
    Ok(())
}
fn admitted(
    bytes: &[u8],
    path: &str,
    limits: &RenderLimits,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<ResolvedTargetBindingPlanV1, E> {
    tightened(limits, inputs, k)?;
    k.path(path)?;
    if super::syntax::same(path, &inputs.resource_artifact.path, k)? {
        return Err(R::Integrity.into());
    }
    if bytes.len() as u64 > k.byte_limit() {
        return Err(R::Limit.into());
    }
    let owned = Owned::<TargetBindingPlanV1>::decode(bytes, k)?;
    super::validate::validate(owned.get(), inputs, k, context)?;
    resource(inputs, k)?;
    total(bytes, path, limits, inputs, k)?;
    k.poll().map_err(|_| R::Limit)?;
    Ok(ResolvedTargetBindingPlanV1 {
        owned,
        terminal: std::cell::Cell::new(None),
    })
}
/// Encode only the canonical DTO bytes before generated artifacts and their enclosing resource.
/// This is deliberately not validation/admission or a checked/source-ready result. Producers
/// retain the same work owner through final validation before publishing a source generation.
pub fn encode_target_binding_plan_with_work_v1(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| {
            let mut copy = Owned::copy(plan, k)?;
            super::canonical::canonicalize(copy.get_mut(), k)?;
            Ok(k.key(copy.get())?)
        },
        super::error::rejected,
    )
}
/// Controlled final neutral-plan owner. Every read checks the caller's live control;
/// the owner still conveys structural metadata, not genuine compiler authority.
pub struct SourceTargetBindingPlanV1 {
    pub(super) resolved: ResolvedTargetBindingPlanV1,
}
impl SourceTargetBindingPlanV1 {
    /// Recheck the exact first terminal state before borrowing admitted metadata.
    pub fn read(
        &self,
        control: &SourceRenderControlV1<'_>,
    ) -> Result<&TargetBindingPlanV1, SourceTypeRenderErrorV1> {
        self.resolved.read(control)
    }
}
/// Validate the complete plan and current resource associations on the original meter.
pub fn validate_target_binding_plan_with_work_v1(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    path: &str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBindingPlanV1, SourceTypeRenderErrorV1> {
    let context = Context::default();
    owner.with_wire(
        request,
        |k| {
            request_matches(request, inputs, k)?;
            let mut copy = Owned::copy(plan, k)?;
            super::canonical::canonicalize(copy.get_mut(), k)?;
            let bytes = k.key(copy.get())?;
            let resolved = admitted(&bytes, path, &request.limits, inputs, k, &context)?;
            Ok(SourceTargetBindingPlanV1 { resolved })
        },
        |error| context.rejected(error),
    )
}
/// Encode and fully validate the complete neutral artifact with no unresolved joins.
pub fn target_binding_plan_with_work_v1(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    path: &str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
    let context = Context::default();
    owner.with_wire(
        request,
        |k| {
            request_matches(request, inputs, k)?;
            let mut copy = Owned::copy(plan, k)?;
            super::canonical::canonicalize(copy.get_mut(), k)?;
            let bytes = k.key(copy.get())?;
            let resolved = admitted(&bytes, path, &request.limits, inputs, k, &context)?;
            let mut origins = Vec::new();
            for row in &resolved.plan().index {
                insert_origin(&mut origins, row.origin, k)?;
            }
            for instance in &resolved.plan().instances {
                for origin in &instance.origins {
                    insert_origin(&mut origins, *origin, k)?;
                }
            }
            let path = super::symbols::copy_text(path, k)?;
            let content = k.digest(&bytes).map_err(|_| R::Limit)?;
            Ok(ArtifactFile {
                path,
                kind: ArtifactKind::Resource,
                media_type: String::from(MEDIA),
                bytes,
                content,
                origin_ids: origins,
            })
        },
        |error| context.rejected(error),
    )
}
pub(super) fn insert_origin(
    values: &mut Vec<OriginId>,
    origin: OriginId,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for value in values.iter() {
        k.unit()?;
        if *value == origin {
            return Ok(());
        }
    }
    k.unit()?;
    if values.len() == values.capacity() {
        for _ in values.iter() {
            k.unit()?;
        }
    }
    values.try_reserve(1).map_err(|_| R::Limit)?;
    values.push(origin);
    let mut at = values.len() - 1;
    while at > 0 {
        k.unit()?;
        if values[at - 1] < values[at] {
            break;
        }
        values.swap(at - 1, at);
        at -= 1;
    }
    Ok(())
}
fn read(
    bytes: &[u8],
    admission: &TargetBindingAdmissionV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<ResolvedTargetBindingPlanV1, E> {
    bounds(admission.limits)?;
    if admission.artifact.kind != ArtifactKind::Resource
        || !super::syntax::same(&admission.artifact.media_type, MEDIA, k)?
        || admission.artifact.bytes != bytes.len() as u64
    {
        return Err(R::Integrity.into());
    }
    if bytes.len() as u64 > admission.limits.artifact_bytes {
        return Err(R::Limit.into());
    }
    let digest = k.digest(bytes).map_err(|_| R::Limit)?;
    if !k.equal(&digest, &admission.artifact.content)? {
        return Err(R::Integrity.into());
    }
    let owner = admitted(
        bytes,
        &admission.artifact.path,
        admission.limits,
        admission.inputs,
        k,
        context,
    )?;
    for origin in &admission.artifact.origin_ids {
        if k.find(
            &admission.inputs.resource.admitted_data().origins.entries,
            origin,
            |o| &o.id,
        )?
        .is_none()
        {
            return Err(R::MissingReference.into());
        }
    }
    Ok(owner)
}
/// Independently admit actual supplied bytes under external identities and tight budgets.
/// No filesystem, helper discovery, source handle reconstruction or loader authority is used.
pub fn read_target_binding_plan_v1(
    bytes: &[u8],
    admission: &TargetBindingAdmissionV1<'_>,
) -> Result<ResolvedTargetBindingPlanV1, E> {
    bounds(admission.limits)?;
    crate::semantic::target_resource::with_independent_kernel(admission.limits, |k| {
        read(bytes, admission, k, &Context::default())
    })
}
/// Admit bytes without resetting any planning/encoding/resource work already performed.
pub fn read_target_binding_plan_with_work_v1(
    request: &TypeEmissionRequest,
    bytes: &[u8],
    admission: &TargetBindingAdmissionV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetBindingPlanV1, SourceTypeRenderErrorV1> {
    let context = Context::default();
    owner.with_wire(
        request,
        |k| {
            request_matches(request, admission.inputs, k)?;
            Ok(SourceTargetBindingPlanV1 {
                resolved: read(bytes, admission, k, &context)?,
            })
        },
        |error| context.rejected(error),
    )
}
