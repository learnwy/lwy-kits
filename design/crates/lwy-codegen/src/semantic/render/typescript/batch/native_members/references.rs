//! Exact original source selections resolve to admitted references, never names alone.
use super::super::super::signature_plan::ReferencePlan as R;
use super::{model::*, shapes::rejected};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::{DeclArgument, DeclType},
    target_resource::{SourceTargetWorkV1, SupportTypeShapeV1, TargetResourceReadErrorV1 as E},
    target_types::TargetTypeRefV1,
};

pub(in crate::semantic::render::typescript) fn same(
    a: R<'_>,
    b: R<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    owner.with_wire(
        owner.request(),
        |k| match (a, b) {
            (R::Graph(a), R::Graph(b)) => {
                k.unit()?;
                Ok(a == b)
            }
            (R::Graph(a), R::Supplied(b)) => k.equal(&TargetTypeRefV1::Graph(a), b),
            (R::Supplied(a), R::Graph(b)) => k.equal(a, &TargetTypeRefV1::Graph(b)),
            (R::Supplied(a), R::Supplied(b)) => k.equal(a, b),
        },
        rejected,
    )
}

pub(in crate::semantic::render::typescript) fn source<'a>(
    source: &'a DeclType,
    inputs: NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<R<'a>, SourceTypeRenderErrorV1> {
    let mapped = owner.with_wire(
        inputs.request,
        |k| {
            let mut found = None;
            for mapping in inputs.types {
                k.unit()?;
                if k.equal(mapping.source, source)? {
                    if found.is_some() {
                        return Err(E::DuplicateKey);
                    }
                    found = Some(mapping.target);
                }
            }
            Ok(found)
        },
        rejected,
    )?;
    if let Some(reference) = mapped {
        inputs.view.definition_with_work(reference, owner)?;
        return Ok(R::Supplied(reference));
    }
    // A plain type renderer may have no checked binding plan. Use its exact
    // concrete admitted references; a bound caller's checked map wins above.
    let mut found = None;
    for node in &inputs.request.graph.nodes {
        let candidate = R::Graph(node.id);
        if matches_source(source, candidate, inputs, owner)? {
            if found.is_some() {
                return owner.reject(rejected(E::DuplicateKey));
            }
            found = Some(candidate);
        }
    }
    if let Some(found) = found {
        return Ok(found);
    }
    for definition in inputs.support {
        let candidate = R::Supplied(&definition.reference);
        if matches_source(source, candidate, inputs, owner)? {
            if found.is_some() {
                return owner.reject(rejected(E::DuplicateKey));
            }
            inputs
                .view
                .definition_with_work(&definition.reference, owner)?;
            found = Some(candidate);
        }
    }
    match found {
        Some(found) => Ok(found),
        None => owner.reject(rejected(E::MissingReference)),
    }
}

fn matches_source(
    logical: &DeclType,
    reference: R<'_>,
    inputs: NativeMemberInputs<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    owner.with_wire(inputs.request, |k| {
        // The finite logical syntax bounds this borrowed work stack. No graph
        // expansion or recursive clone/drop is performed by the matcher.
        let capacity = k.key(logical)?.len();
        k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
        let mut pending = Vec::new();
        pending.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
        pending.push((logical, reference));
        while let Some((logical, reference)) = pending.pop() {
            k.unit()?;
            let DeclType::Named { symbol, args } = logical else { return Ok(false); };
            let graph = match reference {
                R::Graph(id) => Some(id),
                R::Supplied(TargetTypeRefV1::Graph(id)) => Some(*id),
                _ => None,
            };
            if let Some(id) = graph {
                let node = k.find(&inputs.request.graph.nodes, &id, |node| &node.id)?.ok_or(E::MissingReference)?;
                if let TypeShape::Scalar(kind) = &node.shape {
                    if !args.is_empty() { return Ok(false); }
                    let mut matched = false;
                    for scalar in inputs.scalars {
                        k.unit()?;
                        matched |= scalar.kind == *kind && k.equal(scalar.declaration, symbol)?;
                    }
                    for support in inputs.support {
                        k.unit()?;
                        if let TargetTypeRefV1::Library { declaration, arguments } = &support.reference {
                            matched |= arguments.is_empty() &&
                                matches!(&support.shape, SupportTypeShapeV1::Scalar(actual) if actual == kind) &&
                                k.equal(declaration, symbol)?;
                        }
                    }
                    if !matched { return Ok(false); }
                    continue;
                }
                let Some(identity) = node.shape.identity() else { return Ok(false); };
                if !k.equal(&identity.declaration, symbol)? || !identity.const_arguments.is_empty() ||
                    identity.type_arguments.len() != args.len() { return Ok(false); }
                for (argument, id) in args.iter().zip(&identity.type_arguments) {
                    let DeclArgument::Type(ty) = argument else { return Ok(false); };
                    pending.push((ty, R::Graph(*id)));
                }
            } else {
                let R::Supplied(TargetTypeRefV1::Library { declaration, arguments }) = reference else { return Ok(false); };
                if !k.equal(declaration, symbol)? || arguments.len() != args.len() { return Ok(false); }
                for (source, target) in args.iter().zip(arguments) {
                    let DeclArgument::Type(ty) = source else { return Ok(false); };
                    pending.push((ty, R::Supplied(target)));
                }
            }
        }
        Ok(true)
    }, rejected)
}
