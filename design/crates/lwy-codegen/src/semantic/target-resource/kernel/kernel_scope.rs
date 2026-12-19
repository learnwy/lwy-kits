//! Independent readers retain their original meter without exposing a Kernel constructor.
use super::super::TargetResourceReadErrorV1 as E;
use super::Kernel;
use crate::semantic::{render_control::*, request::RenderLimits};

struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
/// Run an independent reader on its existing fixed-control budget policy.
/// Neither Kernel lifetime may escape or unify with a captured callback Kernel.
/// The entry lends operations, never a constructible/replacement Kernel value.
pub(in crate::semantic) fn with_independent_kernel<T, X: From<E>>(
    limits: &RenderLimits,
    run: impl for<'w, 'p> FnOnce(&mut Kernel<'w, 'p>) -> Result<T, X>,
) -> Result<T, X> {
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = RenderWorkV1::new(control, limits.steps).map_err(|_| E::Limit)?;
    run(&mut Kernel {
        work: &mut work,
        bytes: limits.artifact_bytes,
    })
}
