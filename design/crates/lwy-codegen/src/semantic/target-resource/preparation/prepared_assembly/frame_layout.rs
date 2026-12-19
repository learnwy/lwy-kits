use super::*;

impl PreparedTargetTypesV1 {
    /// Borrow an actual admitted frame layout with the original preparation's
    /// ledger and cancellation state. No resolver starts an independent budget.
    pub fn frame_layout_with_work_v1<'a>(
        &'a self,
        symbol: &crate::semantic::graph::RenderSymbolId,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&'a FrameLayoutV1, SourceTypeRenderErrorV1> {
        let view = self.read_with_work(owner)?;
        let request = owner.request();
        owner.with_wire(
            request,
            |k| {
                k.find(&view.resource.admitted_data().layouts, symbol, |layout| {
                    &layout.symbol
                })?
                .ok_or(E::MissingReference)
            },
            super::super::super::assembly::admission::source::mapped,
        )
    }
}
