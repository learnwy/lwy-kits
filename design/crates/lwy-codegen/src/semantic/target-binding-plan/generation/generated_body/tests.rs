//! Unrun synthetic structural association tests, never an APP/Source execution oracle.
use super::super::super::*;
use super::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_resource::*, target_types::*,
    validate::*,
};
use std::cell::Cell;
mod fixture;
mod associations;
mod artifact_checks;
mod publication;
mod provider_checks;
mod pre_inputs;
use fixture::Fixture;

struct Probe {
    state: Cell<RenderControlStateV1>,
    calls: Cell<usize>,
    at: Cell<usize>,
}
impl Probe {
    fn continuing() -> Self {
        Self {
            state: Cell::new(RenderControlStateV1::Continue),
            calls: Cell::new(0),
            at: Cell::new(usize::MAX),
        }
    }
}
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        let call = self.calls.get() + 1;
        self.calls.set(call);
        if call >= self.at.get() {
            self.state.get()
        } else {
            RenderControlStateV1::Continue
        }
    }
}
