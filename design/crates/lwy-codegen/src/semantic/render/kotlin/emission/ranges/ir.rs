//! Record the physical ABI in the same branches that emit the declarations.
use super::{
    family::{Body, Operation},
    range,
};
use crate::semantic::render::kotlin::emission::structure::source::Spans;
use crate::semantic::render::kotlin::emission_ir::{
    Declaration, KotlinContextV1 as C, KotlinResultV1 as R,
};
use crate::semantic::{
    symbol::ArtifactFile,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::kotlin::emission) fn context(operation: Operation) -> C {
    match operation.body {
        Body::Range(range::Body::Reverse | range::Body::Equal) => C::Work,
        Body::CollectionMake(_) => C::Collections,
        _ if operation.store => C::Store,
        _ => C::None,
    }
}

pub(in crate::semantic::render::kotlin::emission) fn result(operation: Operation) -> R {
    match operation.body {
        Body::Range(range::Body::Make | range::Body::At) => R::Verdict,
        Body::Range(range::Body::Count) | Body::DebugLimitsMake => R::Value,
        _ if operation.verdict.is_some() => R::CallVerdict,
        _ => R::Call,
    }
}

pub(in crate::semantic::render::kotlin::emission) fn record(
    declarations: &mut Vec<Declaration>,
    operations: &[TypeOperationV1],
    source: &[Option<Operation>; 6],
    spans: &Spans,
    file: &ArtifactFile,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for operation in operations {
        k.unit()?;
        let (span, context, result) = if operation.role == ValueOperationRoleV1::Clone {
            (spans[1].as_ref(), C::None, R::Call)
        } else if operation.role == ValueOperationRoleV1::Release {
            (spans[2].as_ref(), C::None, R::Release)
        } else if let Some((index, actual)) =
            source.iter().flatten().enumerate().find(|(_, candidate)| {
                candidate.role == operation.role && candidate.member == operation.member.as_deref()
            })
        {
            let slot = match actual.body {
                Body::DebugLimitsMake => 1,
                Body::Range(_) => 1 + index,
                _ => 6 + index,
            };
            (spans[slot].as_ref(), context(*actual), result(*actual))
        } else {
            let index = match operation.role {
                ValueOperationRoleV1::Equal => 12,
                ValueOperationRoleV1::Compare => 13,
                _ => return Err(E::ProjectionMismatch),
            };
            (spans[index].as_ref(), C::Store, R::Call)
        };
        let span = span.ok_or(E::SymbolMismatch)?;
        if span.start > span.end || span.end > file.bytes.len() as u64 {
            return Err(E::SymbolMismatch);
        }
        k.admit_items(1)?;
        declarations.try_reserve(1).map_err(|_| E::Limit)?;
        declarations.push(Declaration {
            operation: k.copy(operation)?,
            span: k.copy(span)?,
            context,
            result,
            artifact: k.copy(&file.content)?,
            construction: None,
            invocation: None,
            witnesses: Vec::new(),
        });
    }
    Ok(())
}
