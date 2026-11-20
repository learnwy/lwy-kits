//! Concrete source-type/resource correspondence; nominal bodies stay table references.
use super::super::semantic_inputs::SemanticInputs;
use super::super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{DeclarationBodyV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
mod shape_view;
use shape_view::*;
/// Reuse the existing metered table lookup for a retained helper/representation reference.
pub(in crate::semantic::target_binding_plan) fn resolve_reference(
    reference: &TargetTypeRefV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = definition(Ref::Target(reference), inputs, k)?;
    k.unit()?;
    let definition = inputs
        .view
        .definitions
        .get(id.0 as usize)
        .ok_or(R::MissingReference)?;
    if matches!(
        definition.body,
        crate::semantic::target_resource::DefinitionBodyV1::InternalHasherBorrow { .. }
    ) {
        return Err(R::GraphInvalid.into());
    }
    Ok(())
}
fn source_target<'a>(
    source: &DeclType,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a TargetTypeRefV1, E> {
    let mut found = None;
    for input in inputs.types {
        k.unit()?;
        if k.equal(input.source, source)? {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(input.target);
        }
    }
    found.ok_or(R::MissingReference.into())
}
fn type_declaration(
    symbol: &RenderSymbolId,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let r = &inputs.view;
    let d = k
        .find(r.declarations, symbol, |d| &d.symbol)?
        .ok_or(R::MissingReference)?;
    if !matches!(d.body, DeclarationBodyV1::Type { .. }) {
        return Err(E::SignatureMismatch);
    }
    Ok(())
}
fn constructor(
    symbol: &RenderSymbolId,
    kind: BindingConstructorKindV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut found = 0;
    for c in inputs.constructors {
        k.unit()?;
        if k.equal(c.declaration, symbol)? {
            if c.kind != kind {
                return Err(E::SignatureMismatch);
            }
            found += 1;
        }
    }
    if found != 1 {
        return Err(E::SignatureMismatch);
    }
    Ok(())
}
fn compare<'a>(
    source: &'a DeclType,
    reference: Ref<'a>,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut tasks = Stack::new();
    tasks.push((source, reference));
    while let Some((source, reference)) = tasks.pop() {
        k.unit()?;
        let actual = shape(reference, inputs, k)?;
        match (source, actual.kind) {
            (DeclType::Tuple(values), Kind::Tuple) => {
                if values.len() != actual.args.len() {
                    return Err(E::SignatureMismatch);
                }
                for (s, r) in values.iter().zip(actual.args) {
                    k.unit()?;
                    tasks.push((s, r));
                }
            }
            (DeclType::Callable(signature), Kind::Callable(mode, ownership, returns, effects)) => {
                compare_callable(
                    signature,
                    mode,
                    &ownership,
                    returns,
                    effects,
                    &actual.args,
                    &mut tasks,
                    k,
                )?
            }
            (DeclType::Named { symbol, args }, kind) => {
                type_declaration(symbol, inputs, k)?;
                match kind {
                    Kind::Scalar(kind) => {
                        if !args.is_empty() {
                            return Err(E::SignatureMismatch);
                        }
                        let mut count = 0;
                        for s in inputs.scalars {
                            k.unit()?;
                            if k.equal(s.declaration, symbol)? {
                                if s.kind != kind {
                                    return Err(E::SignatureMismatch);
                                }
                                count += 1;
                            }
                        }
                        if count != 1 {
                            return Err(E::SignatureMismatch);
                        }
                    }
                    Kind::Nominal(declaration, consts, order) => {
                        if !k.equal(symbol, declaration)? || args.len() != order.len() {
                            return Err(E::SignatureMismatch);
                        }
                        let (mut ti, mut ci) = (0, 0);
                        for (arg, slot) in args.iter().zip(order) {
                            k.unit()?;
                            match (arg, slot) {
                                (DeclArgument::Type(ty), NominalArgumentV1::Type) => {
                                    tasks.push((
                                        ty,
                                        *actual.args.get(ti).ok_or(E::SignatureMismatch)?,
                                    ));
                                    ti += 1;
                                }
                                (DeclArgument::Length(n), NominalArgumentV1::Length) => {
                                    if consts.get(ci) != Some(n) {
                                        return Err(E::SignatureMismatch);
                                    }
                                    ci += 1;
                                }
                                (
                                    DeclArgument::CodecProfile(actual),
                                    NominalArgumentV1::Codec(expected),
                                ) if actual == expected => {}
                                _ => return Err(E::SignatureMismatch),
                            }
                        }
                        if ti != actual.args.len() || ci != consts.len() {
                            return Err(E::SignatureMismatch);
                        }
                    }
                    Kind::Builtin(kind, length, profile) => {
                        constructor(symbol, kind, inputs, k)?;
                        let mut at = 0;
                        for reference in &actual.args {
                            let Some(DeclArgument::Type(ty)) = args.get(at) else {
                                return Err(E::SignatureMismatch);
                            };
                            tasks.push((ty, *reference));
                            at += 1;
                        }
                        if let Some(n) = length {
                            if !matches!(args.get(at),Some(DeclArgument::Length(v)) if *v==n) {
                                return Err(E::SignatureMismatch);
                            }
                            at += 1;
                        }
                        if let Some(p) = profile {
                            if !matches!(args.get(at),Some(DeclArgument::CodecProfile(v)) if *v==p)
                            {
                                return Err(E::SignatureMismatch);
                            }
                            at += 1;
                        }
                        if at != args.len() {
                            return Err(E::SignatureMismatch);
                        }
                    }
                    Kind::Resource(kind) => {
                        constructor(symbol, BindingConstructorKindV1::Resource, inputs, k)?;
                        let [
                            DeclArgument::Type(DeclType::Named {
                                symbol: actual,
                                args,
                            }),
                        ] = args.as_slice()
                        else {
                            return Err(E::SignatureMismatch);
                        };
                        if !args.is_empty() || !k.equal(kind, actual)? {
                            return Err(E::SignatureMismatch);
                        }
                    }
                    _ => return Err(E::SignatureMismatch),
                }
            }
            _ => return Err(E::SignatureMismatch),
        }
    }
    Ok(())
}
#[expect(
    clippy::too_many_arguments,
    reason = "Compare one borrowed callable without cloning recursive signature trees."
)]
fn compare_callable<'a>(
    s: &'a DeclSignature,
    mode: CallMode,
    ownership: &[Ownership],
    returns: ReturnOwnership,
    effects: &[OperationRef],
    args: &[Ref<'a>],
    tasks: &mut Stack<(&'a DeclType, Ref<'a>)>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !s.type_parameters.is_empty()
        || !s.const_parameters.is_empty()
        || !s.codec_profile_parameters.is_empty()
        || s.parameters.len() != ownership.len()
        || args.len() != ownership.len() + 1
        || s.return_ownership != returns
        || !effects_equal(&s.effects, effects, k)?
        || !matches!(
            (s.call_mode, mode),
            (DeclCallMode::Sync, CallMode::Sync) | (DeclCallMode::Async, CallMode::Async)
        )
    {
        return Err(E::SignatureMismatch);
    }
    for ((p, o), reference) in s.parameters.iter().zip(ownership).zip(args) {
        k.unit()?;
        if p.ownership != *o {
            return Err(E::SignatureMismatch);
        }
        tasks.push((&p.ty, *reference));
    }
    tasks.push((&s.returns, args[ownership.len()]));
    Ok(())
}
fn source_value<T: Wire>(
    value: &T,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for definition in inputs.view.definitions {
        k.unit()?;
        if let crate::semantic::target_resource::DefinitionBodyV1::InternalHasherBorrow {
            reference: TargetTypeRefV1::Library { declaration, .. },
            ..
        } = &definition.body
        {
            crate::semantic::target_resource::kernel::internal_hasher::reject_symbols(
                value,
                declaration,
                k,
            )?;
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn matches<'a>(
    source: &'a DeclType,
    target: &'a TargetTypeRefV1,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    source_value(source, inputs, k)?;
    let expected = source_target(source, inputs, k)?;
    if !k.equal(expected, target)? {
        return Err(E::SignatureMismatch);
    }
    compare(source, Ref::Target(target), inputs, k)
}
pub(in crate::semantic::target_binding_plan) fn callable<'a>(
    signature: &'a DeclSignature,
    target: &'a TargetTypeRefV1,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    source_value(signature, inputs, k)?;
    let actual = shape(Ref::Target(target), inputs, k)?;
    let Kind::Callable(mode, ownership, returns, effects) = actual.kind else {
        return Err(E::SignatureMismatch);
    };
    let mut tasks = Stack::new();
    compare_callable(
        signature,
        mode,
        &ownership,
        returns,
        effects,
        &actual.args,
        &mut tasks,
        k,
    )?;
    while let Some((ty, reference)) = tasks.pop() {
        k.unit()?;
        compare(ty, reference, inputs, k)?;
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn contains_callable(
    source: &DeclType,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    source_value(source, inputs, k)?;
    let start = source_target(source, inputs, k)?;
    let mut tasks = Stack::new();
    tasks.push(Ref::Target(start));
    let mut visited = Vec::new();
    visited
        .try_reserve_exact(inputs.view.definitions.len())
        .map_err(|_| R::Limit)?;
    while let Some(reference) = tasks.pop() {
        k.unit()?;
        let id = definition(reference, inputs, k)?;
        let mut seen = false;
        for prior in &visited {
            k.unit()?;
            if *prior == id {
                seen = true;
                break;
            }
        }
        if seen {
            continue;
        }
        visited.push(id);
        let actual = shape(reference, inputs, k)?;
        if matches!(actual.kind, Kind::Callable(..)) {
            return Ok(true);
        }
        for next in actual.all {
            k.unit()?;
            tasks.push(next);
        }
    }
    Ok(false)
}

fn effects_equal(
    a: &[OperationRef],
    b: &[OperationRef],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !k.equal(a, b)? {
            return Ok(false);
        }
    }
    Ok(true)
}
