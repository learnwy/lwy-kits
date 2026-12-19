//! Ordinary structural preparation borrows the original owner instead of a bound identity.
use super::super::super::{
    graph::checked_graph::CheckedTargetGraphV1, wire::closed_wire::Kernel, *,
};
use crate::semantic::{render_control::*, request::*, target_types::*, validate::*};

/// Call-local checked graph lease; no request/support copy or source capability is made.
/// The exclusive owner borrow prevents presenting the view to a fresh meter.
pub(in crate::semantic) struct PreparedStructuralTargetTypeViewV1<'i, 'w, 'r, 'p> {
    request: &'i TypeEmissionRequest,
    options: &'i TargetRenderOptionsV1,
    owner: &'w mut SourceTargetWorkV1<'r, 'p>,
}
impl<'i, 'r, 'p> PreparedStructuralTargetTypeViewV1<'i, '_, 'r, 'p> {
    /// Traverse borrowed checked metadata through the exact original Kernel.
    pub(in crate::semantic) fn with_checked_graph<T, X>(
        &mut self,
        run: impl FnOnce(CheckedTargetGraphV1<'i>, &mut Kernel<'_, '_>) -> Result<T, X>,
        rejected: impl FnOnce(X) -> RenderRejected,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.owner.with_wire(
            self.request,
            |k| {
                run(
                    CheckedTargetGraphV1::new(self.request, &self.options.layouts),
                    k,
                )
            },
            rejected,
        )
    }
    /// Compose emission stages on the held owner without restarting validation or work.
    /// Metadata borrowed from the checked graph may remain live during this callback.
    #[cfg(test)]
    pub(in crate::semantic) fn with_work<T>(
        &mut self,
        run: impl FnOnce(&mut StructuralTargetWorkV1<'_, 'r, 'p>) -> Result<T, SourceTypeRenderErrorV1>,
    ) -> Result<T, SourceTypeRenderErrorV1> {
        self.owner.check(self.request, None)?;
        let result = run(&mut StructuralTargetWorkV1::new(self.owner));
        match result {
            Ok(value) => {
                self.owner.poll()?;
                Ok(value)
            }
            Err(SourceTypeRenderErrorV1::Rejected(error)) => self.owner.reject(error),
            Err(error) => {
                self.owner.poll()?;
                Err(error)
            }
        }
    }
}
/// Check an ordinary graph using only the original structural arguments and meter.
/// An attached Range supplies its genuine validation and approved protocol inputs.
pub(in crate::semantic) fn prepare_structural_target_type_view_with_work_v1<'i, 'w, 'r, 'p>(
    request: &'i TypeEmissionRequest,
    options: &'i TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    owner: &'w mut SourceTargetWorkV1<'r, 'p>,
) -> Result<PreparedStructuralTargetTypeViewV1<'i, 'w, 'r, 'p>, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    let range = owner.range_inputs()?;
    if range.as_ref().is_some_and(|range| {
        !std::ptr::eq(range.request, request) || !std::ptr::eq(range.validation, validation)
    }) {
        return owner.reject(super::super::super::assembly::admission::source::mapped(
            TargetResourceReadErrorV1::RequestMismatch,
        ));
    }
    owner.with_wire(
        request,
        |k| super::structural_checks::validate(request, options, validation, range.as_ref(), k),
        |error| error,
    )?;
    Ok(PreparedStructuralTargetTypeViewV1 {
        request,
        options,
        owner,
    })
}
