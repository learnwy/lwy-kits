//! Final association consumes only a real retained assembly and the same attempt.
use super::*;
use crate::semantic::target_resource::closed_wire::*;
use crate::semantic::{
    render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
};
use TargetResourceReadErrorV1 as R;

#[expect(
    clippy::too_many_arguments,
    reason = "Bind independent facts, actual assembly and original identity without constructing a provisional resource."
)]
pub(super) fn finalize_inputs_with_work(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    facts: &TargetBindingPreInputsV1<'_>,
    path: &str,
    identity: &WorkIdentity,
    assembly: &PreparedTargetTypesV1,
    declarations: &[BindingArtifactInputV1<'_>],
    body: Option<&GeneratedBodyAdmissionV1<'_>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FinalizedTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check_identity(identity)?;
    let view = assembly.read_with_work(owner)?;
    let inputs = facts.final_inputs(view, declarations);
    // Compare actual indexed bytes to the prepared canonical plan before invoking
    // the full existing final reader. This never rewrites a plan/resource digest.
    let expected = encode_concrete_plan(request, plan, owner)?;
    let view = assembly.read_with_work(owner)?;
    let actual = view.artifacts.get(path);
    let artifact = owner.with_wire(
        request,
        |k| {
            k.path(path)?;
            let actual = actual.ok_or(R::Integrity)?;
            if !k
                .compare_bytes(&expected, actual)
                .map_err(|_| R::Limit)?
                .is_eq()
            {
                return Err(TargetBindingReadErrorV1::Resource(R::Integrity));
            }
            let resource = view.resource.admitted_data();
            let path = super::symbols::copy_text(path, k)?;
            let artifact = k
                .find(&resource.artifacts, &path, |a| &a.path)?
                .ok_or(R::Integrity)?;
            Ok(k.copy(artifact)?)
        },
        super::error::rejected,
    )?;
    let admitted = read_target_binding_plan_with_work_v1(
        request,
        &expected,
        &TargetBindingAdmissionV1 {
            artifact: &artifact,
            limits: &request.limits,
            inputs: &inputs,
        },
        owner,
    )?;
    let identity = owner.bind_identity()?;
    let view = assembly.read_with_work(owner)?;
    owner.with_wire(
        request,
        |k| {
            let body_links = match body {
                Some(body) => {
                    super::generated_body::admit(admitted.resolved.plan(), &inputs, body, k)?
                }
                None => Vec::new(),
            };
            let mut output = copy_output(view.types, facts.binding, admitted.resolved, k)?;
            output.body_links = body_links;
            Ok(FinalizedTargetBoundTypesV1 { output, identity })
        },
        super::error::rejected,
    )
}
pub(super) fn copy_output(
    types: &TargetTypesV1,
    binding: &TargetRequestBindingV1,
    plan: ResolvedTargetBindingPlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetBoundTypesV1, TargetBindingReadErrorV1> {
    let capacity = k.encoded_len(&types.api)?.checked_mul(2).ok_or(R::Limit)?;
    k.admit_items(capacity as u64).map_err(|_| R::Limit)?;
    let cleanup = Cleanup::new(capacity)?;
    let binding = k.copy(binding)?;
    let rendered = copy_rendered(&types.rendered, k)?;
    let mut output = TargetBoundTypesV1 {
        types: None,
        binding,
        plan,
        cleanup,
        body_links: Vec::new(),
    };
    let api = k.copy(&types.api)?;
    output.types = Some(TargetTypesV1 { rendered, api });
    Ok(output)
}
fn encode_concrete_plan(
    request: &TypeEmissionRequest,
    plan: &TargetBindingPlanV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
    encode_target_binding_plan_with_work_v1(request, plan, owner)
}
fn copy_rendered(
    types: &RenderedTypes,
    k: &mut Kernel<'_, '_>,
) -> Result<RenderedTypes, TargetBindingReadErrorV1> {
    k.admit_items(types.files.len() as u64)
        .map_err(|_| R::Limit)?;
    let mut files = Vec::new();
    files
        .try_reserve_exact(types.files.len())
        .map_err(|_| R::Limit)?;
    for file in &types.files {
        k.unit()?;
        let mut bytes = k.buffer(file.bytes.len() as u64).map_err(|_| R::Limit)?;
        k.append(&mut bytes, &file.bytes).map_err(|_| R::Limit)?;
        files.push(ArtifactFile {
            path: k.copy(&file.path)?,
            kind: file.kind,
            media_type: k.copy(&file.media_type)?,
            bytes: k.finish(bytes).map_err(|_| R::Limit)?,
            content: k.copy(&file.content)?,
            origin_ids: k.copy(&file.origin_ids)?,
        });
    }
    Ok(RenderedTypes {
        files,
        symbols: k.copy(&types.symbols)?,
        alias_symbols: k.copy(&types.alias_symbols)?,
        helper_requirements: k.copy(&types.helper_requirements)?,
        origins: k.copy(&types.origins)?,
    })
}
