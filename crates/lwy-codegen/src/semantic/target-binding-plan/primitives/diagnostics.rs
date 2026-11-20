//! Call-local diagnostic provenance; never source authority or reusable work state.
use super::super::TargetBindingReadErrorV1;
use crate::semantic::{
    graph::OriginId,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::Kernel},
    validate::{RenderDiagnostic, RenderRejected, Severity},
};
use std::cell::{Cell, RefCell};
#[derive(Default)]
pub(in crate::semantic::target_binding_plan) struct Context {
    origin: Cell<Option<OriginId>>,
    related: Cell<Option<OriginId>>,
    lengths: Cell<Option<(u64, u64)>>,
    preparation: RefCell<Option<RenderDiagnostic>>,
}
impl Context {
    pub(in crate::semantic::target_binding_plan) fn at(&self, origin: OriginId) {
        self.origin.set(Some(origin));
        self.related.set(None);
        self.lengths.set(None);
    }
    pub(in crate::semantic::target_binding_plan) fn collision(&self, origin: OriginId) {
        self.related.set(Some(origin));
    }
    pub(in crate::semantic::target_binding_plan) fn limit(&self, required: u64, available: u64) {
        self.lengths.set(Some((required, available)));
    }
    pub(in crate::semantic::target_binding_plan) fn stage(
        &self,
        k: &mut Kernel<'_, '_>,
        stage: &'static str,
    ) {
        k.limit_stage(stage);
    }
    pub(in crate::semantic::target_binding_plan) fn prepare<T>(
        &self,
        k: &mut Kernel<'_, '_>,
        run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, TargetBindingReadErrorV1>,
    ) -> Result<T, TargetBindingReadErrorV1> {
        self.capture(k, "binding_inputs", "render.binding.bound", run)
    }
    pub(in crate::semantic::target_binding_plan) fn finalize<T>(
        &self,
        retained: bool,
        k: &mut Kernel<'_, '_>,
        stage: &'static str,
        run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, TargetBindingReadErrorV1>,
    ) -> Result<T, TargetBindingReadErrorV1> {
        if retained {
            self.capture(k, stage, "render.binding.final.bound", run)
        } else {
            run(k)
        }
    }
    fn capture<T>(
        &self,
        k: &mut Kernel<'_, '_>,
        stage: &'static str,
        prefix: &'static str,
        run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<T, TargetBindingReadErrorV1>,
    ) -> Result<T, TargetBindingReadErrorV1> {
        k.begin_limit_capture(stage);
        let result = run(k);
        let (stage, bound, remaining) = k.take_limit_capture();
        if let (Err(error), Some((stage, start))) = (&result, stage) {
            let performed = k.performed();
            let stage_work = performed - start;
            let (dimension, measured) = match bound {
                Some((dimension, required, available)) => (dimension, Some((required, available))),
                None if *error == TargetBindingReadErrorV1::Resource(R::Limit) => {
                    ("unclassified", None)
                }
                None => ("none", None),
            };
            let mut message = format!("{stage},{performed},{stage_work},{remaining}");
            if let Some((required, available)) = measured {
                use std::fmt::Write;
                let _ = write!(message, ",{required},{available}");
            }
            self.preparation.replace(Some(RenderDiagnostic {
                code: format!("{prefix}.{dimension}"),
                severity: Severity::Error,
                message,
                origin: None,
                related: vec![],
            }));
        }
        result
    }
    pub(in crate::semantic::target_binding_plan) fn rejected(
        &self,
        error: TargetBindingReadErrorV1,
    ) -> RenderRejected {
        let related = self.related.get().into_iter().collect();
        let mut result = super::error::diagnostic(error, self.origin.get(), related);
        if let Some((required, available)) = self.lengths.get() {
            result.diagnostics[0].message =
                format!("Neutral binding name requires {required} bytes; available {available}");
        }
        if let Some(diagnostic) = self.preparation.take() {
            result.diagnostics.push(diagnostic);
        }
        result
    }
}
