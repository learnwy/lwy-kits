//! Call-local diagnostic provenance; never source authority or reusable work state.
use super::TargetBindingReadErrorV1;
use crate::semantic::{graph::OriginId, validate::RenderRejected};
use std::cell::Cell;
#[derive(Default)]
pub(super) struct Context {
    origin: Cell<Option<OriginId>>,
    related: Cell<Option<OriginId>>,
    lengths: Cell<Option<(u64, u64)>>,
}
impl Context {
    pub(super) fn at(&self, origin: OriginId) {
        self.origin.set(Some(origin));
        self.related.set(None);
        self.lengths.set(None);
    }
    pub(super) fn collision(&self, origin: OriginId) {
        self.related.set(Some(origin));
    }
    pub(super) fn limit(&self, required: u64, available: u64) {
        self.lengths.set(Some((required, available)));
    }
    pub(super) fn rejected(&self, error: TargetBindingReadErrorV1) -> RenderRejected {
        let related = self.related.get().into_iter().collect();
        let mut result = super::error::diagnostic(error, self.origin.get(), related);
        if let Some((required, available)) = self.lengths.get() {
            result.diagnostics[0].message =
                format!("Neutral binding name requires {required} bytes; available {available}");
        }
        result
    }
}
