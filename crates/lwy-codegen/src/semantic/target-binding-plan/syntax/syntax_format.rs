//! Checked Format semantics and real admitted scalar identities.
use super::super::super::semantic_inputs::SemanticInputs;
use super::super::super::*;
use crate::semantic::target_resource::TargetResourceReadErrorV1 as R;
use crate::semantic::{
    graph::*, request::*, target_resource::wire::closed_wire::*, target_types::*,
};
use TargetBindingReadErrorV1 as E;
pub(in crate::semantic::target_binding_plan) fn scalar(
    ty: &DeclType,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<ScalarKind, E> {
    let DeclType::Named { symbol, args } = ty else {
        return Err(E::SignatureMismatch);
    };
    if !args.is_empty() {
        return Err(E::SignatureMismatch);
    }
    let mut found = None;
    for input in inputs.scalars {
        k.unit()?;
        if k.equal(input.declaration, symbol)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(input.kind);
        }
    }
    found.ok_or(E::SignatureMismatch)
}
pub(in crate::semantic::target_binding_plan) fn has_scalar(
    ty: &DeclType,
    kind: ScalarKind,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(scalar(ty, inputs, k)? == kind)
}
fn named(ty: &DeclType, symbol: &RenderSymbolId, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if let DeclType::Named {
        symbol: actual,
        args,
    } = ty
    {
        Ok(args.is_empty() && k.equal(actual, symbol)?)
    } else {
        Ok(false)
    }
}
pub(in crate::semantic::target_binding_plan) fn format(
    plan: &FormatIdentityV1,
    signature: &DeclSignature,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if plan.argument_count as usize != signature.parameters.len() {
        return Err(E::SignatureMismatch);
    }
    let mut used = Vec::new();
    used.try_reserve_exact(signature.parameters.len())
        .map_err(|_| R::Limit)?;
    for _ in &signature.parameters {
        k.unit()?;
        used.push(false);
    }
    for segment in &plan.segments {
        k.unit()?;
        if let FormatSegmentV1::Hole { argument, spec } = segment {
            let parameter = signature
                .parameters
                .get(*argument as usize)
                .ok_or(E::SignatureMismatch)?;
            used[*argument as usize] = true;
            let kind = scalar(&parameter.ty, inputs, k)?;
            let integer = matches!(
                kind,
                ScalarKind::Int8
                    | ScalarKind::Int16
                    | ScalarKind::Int32
                    | ScalarKind::Int64
                    | ScalarKind::UInt8
                    | ScalarKind::UInt16
                    | ScalarKind::UInt32
                    | ScalarKind::UInt64
                    | ScalarKind::BigInt
            );
            let text = matches!(kind, ScalarKind::String | ScalarKind::Scalar);
            let float = matches!(kind, ScalarKind::Float32 | ScalarKind::Float64);
            let valid = match spec {
                FormatSpec::Default => {
                    integer
                        || text
                        || float
                        || matches!(
                            kind,
                            ScalarKind::Bool
                                | ScalarKind::Unit
                                | ScalarKind::Duration
                                | ScalarKind::Decimal
                        )
                }
                FormatSpec::Text => text,
                FormatSpec::Bool => kind == ScalarKind::Bool,
                FormatSpec::Unit => kind == ScalarKind::Unit,
                FormatSpec::Duration => kind == ScalarKind::Duration,
                FormatSpec::Integer { radix, .. } => integer && (2..=36).contains(radix),
                FormatSpec::Float(_) => float,
                FormatSpec::Decimal(_) => kind == ScalarKind::Decimal,
            };
            if !valid {
                return Err(E::SignatureMismatch);
            }
        }
    }
    let mut next = 0usize;
    for (index, used) in used.into_iter().enumerate() {
        k.unit()?;
        if !used {
            return Err(E::SignatureMismatch);
        }
        if plan.referenced_arguments.get(next).copied()
            != Some(u32::try_from(index).map_err(|_| R::Limit)?)
        {
            return Err(E::SignatureMismatch);
        }
        next += 1;
    }
    if next != plan.referenced_arguments.len() {
        return Err(E::SignatureMismatch);
    }
    let DeclType::Named { symbol, args } = &signature.returns else {
        return Err(E::SignatureMismatch);
    };
    if !k.equal(symbol, inputs.result)? || args.len() != 2 {
        return Err(E::SignatureMismatch);
    }
    let (DeclArgument::Type(string), DeclArgument::Type(error)) = (&args[0], &args[1]) else {
        return Err(E::SignatureMismatch);
    };
    if !has_scalar(string, ScalarKind::String, inputs, k)? || !named(error, inputs.size_error, k)? {
        return Err(E::SignatureMismatch);
    }
    Ok(())
}
