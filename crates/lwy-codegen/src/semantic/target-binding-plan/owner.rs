//! Private owned decoding reserves iterative disposal before any validation failure.
use super::TargetBindingReadErrorV1;
use crate::semantic::target_resource::closed_wire::*;
#[cfg(test)]
#[path = "cleanup-observer.rs"]
pub(super) mod cleanup_observer;
pub(super) struct Owned<T: Wire> {
    pub(super) value: Option<T>,
    pub(super) cleanup: Cleanup,
}
impl<T: Wire> Owned<T> {
    pub(super) fn get(&self) -> &T {
        self.value.as_ref().expect("live binding owner")
    }
    pub(super) fn get_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("live binding owner")
    }
    pub(super) fn decode(
        bytes: &[u8],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, TargetBindingReadErrorV1> {
        let (value, cleanup) = k.decode_with_cleanup::<T>(bytes)?;
        Ok(Self {
            value: Some(value),
            cleanup,
        })
    }
    pub(super) fn copy(
        value: &T,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, TargetBindingReadErrorV1> {
        let (value, cleanup) = k.materialize_with_cleanup(value)?;
        Ok(Self {
            value: Some(value),
            cleanup,
        })
    }
}
impl<T: Wire> Drop for Owned<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            #[cfg(test)]
            let _observation = cleanup_observer::begin(&value);
            value.discard(&mut self.cleanup);
        }
    }
}

/// Fully admitted immutable neutral plan; never a checked or executable capability.
pub struct ResolvedTargetBindingPlanV1 {
    pub(super) owned: Owned<super::TargetBindingPlanV1>,
    pub(super) terminal:
        std::cell::Cell<Option<crate::semantic::render_control::RenderControlStateV1>>,
}
impl ResolvedTargetBindingPlanV1 {
    /// Borrow complete immutable metadata; no live source authority is granted.
    pub fn plan(&self) -> &super::TargetBindingPlanV1 {
        self.owned.get()
    }
    /// Recheck a live caller's control before exposing structural metadata.
    pub fn read(
        &self,
        control: &crate::semantic::render_control::SourceRenderControlV1<'_>,
    ) -> Result<&super::TargetBindingPlanV1, crate::semantic::render_control::SourceTypeRenderErrorV1>
    {
        use crate::semantic::render_control::*;
        let terminal = self.terminal.get();
        if let Some(state) = terminal {
            return match state {
                RenderControlStateV1::Cancelled => Err(SourceTypeRenderErrorV1::Cancelled),
                RenderControlStateV1::Invalidated => Err(SourceTypeRenderErrorV1::Invalidated),
                RenderControlStateV1::Continue => unreachable!("terminal control"),
            };
        }
        let observed = RenderWorkV1::new(*control, 1).and_then(|mut work| work.poll());
        match observed {
            Ok(()) => Ok(self.plan()),
            Err(SourceTypeRenderErrorV1::Cancelled) => {
                self.terminal.set(Some(RenderControlStateV1::Cancelled));
                Err(SourceTypeRenderErrorV1::Cancelled)
            }
            Err(SourceTypeRenderErrorV1::Invalidated) => {
                self.terminal.set(Some(RenderControlStateV1::Invalidated));
                Err(SourceTypeRenderErrorV1::Invalidated)
            }
            Err(error) => Err(error),
        }
    }
}
