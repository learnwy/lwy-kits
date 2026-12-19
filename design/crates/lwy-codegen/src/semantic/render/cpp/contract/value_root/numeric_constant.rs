//! Actual numeric Make port for independently selected niladic native adapters.
use super::*;
use crate::semantic::target_binding_plan::{BindingEntrySignatureV1, BindingReturnV1};
impl CppValueRootSelectionV1<'_> {
    pub(in crate::semantic::render::cpp) fn check_numeric_constant(
        &self,
        signature: &BindingEntrySignatureV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        work.with_wire(
            self.request,
            |k| {
                let BindingReturnV1::Call {
                    result: TargetTypeRefV1::Graph(ty),
                    ownership: ReturnOwnership::Value,
                } = signature.returns
                else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                if !signature.parameters.is_empty() {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let node = k
                    .find(&self.request.graph.nodes, &ty, |n| &n.id)?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if !matches!(node.shape,TypeShape::Scalar(kind) if kind.fixed_integer().is_some()) {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(())
            },
            wire_error,
        )
    }
    /// Select the stored numeric result representation for a niladic native constant.
    pub fn numeric_constant_representations<'s>(
        &'s self,
        signature: &'s BindingEntrySignatureV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyRepresentationInputV1<'s>>, SourceTypeRenderErrorV1> {
        self.check_numeric_constant(signature, work)?;
        work.admit_items(1)?;
        let mut rows = Vec::new();
        rows.try_reserve_exact(1).map_err(|_| allocation())?;
        rows.push(self.representation(
            GeneratedBodyValueV1::BindingReturn(&signature.returns),
            work,
        )?);
        Ok(rows)
    }
    /// The numeric literal is a compiler-selected part of the implicit context;
    /// the original canonical callee/constant meaning remains with the LANG plan.
    pub fn numeric_constant_adapter<'s>(
        &'s self,
        signature: &'s BindingEntrySignatureV1,
        rows: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        self.check_numeric_constant(signature, work)?;
        let expected = self.representation(
            GeneratedBodyValueV1::BindingReturn(&signature.returns),
            work,
        )?;
        work.with_wire(
            self.request,
            |k| {
                let [actual] = rows else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                let GeneratedBodyValueV1::BindingReturn(value) = actual.value else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                if !k.equal(value, &signature.returns)?
                    || !k.equal(actual.revision, expected.revision)?
                    || !k.equal(actual.binding, expected.binding)?
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(())
            },
            wire_error,
        )?;
        Ok(GeneratedBodyAdapterInputV1 {
            binding: &self.numeric_binding,
            signature: GeneratedBodySignatureV1::Binding(signature),
            representations: rows,
        })
    }
}
