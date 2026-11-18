//! Exact direct scalar native-call ports, distinct from literal Make and domain projection.
use super::*;
use crate::semantic::target_binding_plan::{
    BindingEntryContextV1, BindingEntrySignatureV1, BindingParameterV1, BindingReturnV1,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Closed physical SDK ports for original scalar numeric calls.
pub enum CppNativeNumericPortV1 {
    /// Niladic scalar constant producer.
    Constant,
    /// Direct scalar unary operation.
    Unary,
    /// Direct scalar binary operation.
    Binary,
    /// Unary operation with the original domain Result envelope.
    ResultUnary,
    /// Binary operation with the original domain Result envelope.
    ResultBinary,
    /// BigInt div_rem with the original tuple and domain Result envelope.
    ResultPair,
}
impl CppValueRootSelectionV1<'_> {
    fn check_numeric_call(
        &self,
        port: CppNativeNumericPortV1,
        signature: &BindingEntrySignatureV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        if port == CppNativeNumericPortV1::Constant {
            return self.check_numeric_constant(signature, work);
        }
        work.with_wire(self.request, |k| {
            use CppNativeNumericPortV1 as P;
            let BindingReturnV1::Call { result: TargetTypeRefV1::Graph(result), ownership: ReturnOwnership::Value } = signature.returns else { return Err(TargetResourceReadErrorV1::HelperMismatch); };
            let domain=matches!(port,P::ResultUnary|P::ResultBinary|P::ResultPair);
            let count=if matches!(port,P::Unary|P::ResultUnary) { 1 } else { 2 };
            if signature.context!=BindingEntryContextV1::Call || signature.parameters.len()!=count { return Err(TargetResourceReadErrorV1::HelperMismatch); }
            let output=k.find(&self.request.graph.nodes,&result,|n|&n.id)?.ok_or(TargetResourceReadErrorV1::MissingReference)?;
            let success=if domain { let TypeShape::Result{ok,..}=output.shape else { return Err(TargetResourceReadErrorV1::HelperMismatch); };ok } else { result };
            let mut first=None;
            for (index,parameter) in signature.parameters.iter().enumerate() {
                k.unit()?;
                let BindingParameterV1::Source { r#type:TargetTypeRefV1::Graph(ty),ownership:Ownership::Value }=parameter else { return Err(TargetResourceReadErrorV1::HelperMismatch); };
                let node=k.find(&self.request.graph.nodes,ty,|n|&n.id)?.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if !matches!(node.shape,TypeShape::Scalar(kind) if kind.fixed_integer().is_some() || matches!(kind,ScalarKind::BigInt|ScalarKind::Decimal|ScalarKind::Float32|ScalarKind::Float64|ScalarKind::Duration)) { return Err(TargetResourceReadErrorV1::HelperMismatch); }
                if index==0 { first=Some(*ty); }
                if port==P::ResultPair {
                    if node.shape!=TypeShape::Scalar(ScalarKind::BigInt) || Some(*ty)!=first { return Err(TargetResourceReadErrorV1::HelperMismatch); }
                } else if index==0 && *ty!=success { return Err(TargetResourceReadErrorV1::HelperMismatch); }
            }
            if port==P::ResultPair {
                let pair=k.find(&self.request.graph.nodes,&success,|n|&n.id)?.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let TypeShape::Tuple(items)=&pair.shape else { return Err(TargetResourceReadErrorV1::HelperMismatch); };
                if items.len()!=2 || items.iter().any(|ty|Some(*ty)!=first) { return Err(TargetResourceReadErrorV1::HelperMismatch); }
            }
            Ok(())
        },wire_error)
    }

    /// Select representations for the exact numeric port and binding signature.
    pub fn numeric_call_representations<'s>(
        &'s self,
        port: CppNativeNumericPortV1,
        signature: &'s BindingEntrySignatureV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyRepresentationInputV1<'s>>, SourceTypeRenderErrorV1> {
        self.check_numeric_call(port, signature, work)?;
        let count = signature
            .parameters
            .len()
            .checked_add(1)
            .ok_or_else(allocation)?;
        work.admit_items(count as u64)?;
        let mut rows = Vec::new();
        rows.try_reserve_exact(count).map_err(|_| allocation())?;
        for parameter in &signature.parameters {
            rows.push(
                self.representation(GeneratedBodyValueV1::BindingParameter(parameter), work)?,
            );
        }
        rows.push(self.representation(
            GeneratedBodyValueV1::BindingReturn(&signature.returns),
            work,
        )?);
        Ok(rows)
    }
    /// Select the real SDK adapter after checking its complete representation rows.
    pub fn numeric_call_adapter<'s>(
        &'s self,
        port: CppNativeNumericPortV1,
        signature: &'s BindingEntrySignatureV1,
        rows: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyAdapterInputV1<'s>, SourceTypeRenderErrorV1> {
        if port == CppNativeNumericPortV1::Constant {
            return self.numeric_constant_adapter(signature, rows, work);
        }
        let expected = self.numeric_call_representations(port, signature, work)?;
        work.with_wire(
            self.request,
            |k| {
                if rows.len() != expected.len() {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                for (actual, expected) in rows.iter().zip(&expected) {
                    let same = match (actual.value, expected.value) {
                        (
                            GeneratedBodyValueV1::BindingParameter(a),
                            GeneratedBodyValueV1::BindingParameter(b),
                        ) => k.equal(a, b)?,
                        (
                            GeneratedBodyValueV1::BindingReturn(a),
                            GeneratedBodyValueV1::BindingReturn(b),
                        ) => k.equal(a, b)?,
                        _ => false,
                    };
                    if !same
                        || !k.equal(actual.revision, expected.revision)?
                        || !k.equal(actual.binding, expected.binding)?
                    {
                        return Err(TargetResourceReadErrorV1::HelperMismatch);
                    }
                }
                Ok(())
            },
            wire_error,
        )?;
        Ok(GeneratedBodyAdapterInputV1 {
            binding: match port {
                CppNativeNumericPortV1::Unary => &self.numeric_unary_binding,
                CppNativeNumericPortV1::Binary => &self.numeric_binary_binding,
                CppNativeNumericPortV1::ResultUnary => &self.numeric_result_unary_binding,
                CppNativeNumericPortV1::ResultBinary => &self.numeric_result_binary_binding,
                CppNativeNumericPortV1::ResultPair => &self.numeric_result_pair_binding,
                CppNativeNumericPortV1::Constant => &self.numeric_binding,
            },
            signature: GeneratedBodySignatureV1::Binding(signature),
            representations: rows,
        })
    }
}
