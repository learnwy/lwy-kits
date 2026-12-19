//! External-context minor-one readers; the expected relation is never decoded.
use super::super::assembly::admission::admit::{Continue, read_with_internal_hasher_work};
use super::super::*;
use crate::semantic::render_control::*;
use TargetResourceReadErrorV1 as E;
/// Minor-one admission requires an independently trusted external relation.
pub struct TargetResourceAdmissionWithInternalHasherV1<'a> {
    /// Existing artifact integrity, original binding and budgets.
    pub base: &'a TargetResourceAdmissionV1,
    /// Original independent selection/approval context, never read from resource bytes.
    pub internal_hasher: &'a InternalHasherSupportInputsV1<'a>,
}
/// Read minor-one structural metadata relative to the external expected relation.
pub fn read_target_type_resource_with_internal_hasher_v1(
    bytes: &[u8],
    admission: &TargetResourceAdmissionWithInternalHasherV1<'_>,
    artifacts: &dyn TargetArtifactBytesV1,
) -> Result<ResolvedTargetTypeResourceV1, E> {
    let probe = Continue;
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        },
        admission.base.limits.steps,
    )
    .map_err(|_| E::Limit)?;
    read_with_internal_hasher_work(
        bytes,
        admission.base,
        artifacts,
        Some(admission.internal_hasher),
        None,
        &mut work,
    )
}
/// Read minor-one metadata without replacing the original request, Range, control or meter.
pub fn read_target_type_resource_with_internal_hasher_with_work_v1(
    bytes: &[u8],
    admission: &TargetResourceAdmissionWithInternalHasherV1<'_>,
    artifacts: &dyn TargetArtifactBytesV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ResolvedTargetTypeResourceV1, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.check(request, None)?;
    let result = read_with_internal_hasher_work(
        bytes,
        admission.base,
        artifacts,
        Some(admission.internal_hasher),
        Some(request),
        &mut owner.work,
    );
    match result {
        Ok(resource) => {
            owner.poll()?;
            Ok(resource)
        }
        Err(error) => owner.reject(super::super::assembly::admission::source::mapped(error)),
    }
}
