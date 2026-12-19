//! Test-only observation of actual outer visits; no operation visit is synthesized.
use crate::semantic::target_resource::wire::closed_wire::Kernel;
use std::cell::RefCell;
type Probe = Box<dyn FnMut(&mut Kernel<'_, '_>)>;
thread_local! { static PROBE: RefCell<Option<Probe>> = RefCell::new(None); }
pub(in crate::semantic) fn set(probe: Option<Probe>) {
    PROBE.with(|slot| *slot.borrow_mut() = probe);
}
pub(super) fn visit(kernel: &mut Kernel<'_, '_>) {
    PROBE.with(|slot| {
        if let Some(probe) = slot.borrow_mut().as_mut() {
            probe(kernel);
        }
    });
}
