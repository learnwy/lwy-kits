//! Frozen public helper and original builtin selections constrain the native ABI.
use super::super::super::signature_plan::ReferencePlan as R;
use super::{model::*, references, shapes::rejected};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::{DeclSignature, DeclType},
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript) fn helper<'a>(
    inputs: NativeMemberInputs<'a>,
    class: &str,
    member: &str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'a TargetHelperBindingV1, SourceTypeRenderErrorV1> {
    owner.with_wire(
        inputs.request,
        |k| {
            let mut found = None;
            for selected in &inputs.options.bindings {
                k.unit()?;
                if !k
                    .compare_bytes(
                        selected.target.package.public_entry.as_bytes(),
                        b"@learnwy/app-core/runtime",
                    )?
                    .is_eq()
                    || !k
                        .compare_bytes(selected.target.name.as_bytes(), member.as_bytes())?
                        .is_eq()
                    || selected.target.module.len() != 1
                    || !k
                        .compare_bytes(selected.target.module[0].as_bytes(), class.as_bytes())?
                        .is_eq()
                {
                    continue;
                }
                if found.is_some() {
                    return Err(E::DuplicateKey);
                }
                if selected.convention != TargetConventionV1::Leaf
                    || selected.target.kind != TargetSymbolKindV1::Function
                {
                    return Err(E::ProjectionMismatch);
                }
                found = Some(selected);
            }
            found.ok_or(E::MissingReference)
        },
        rejected,
    )
}

pub(in crate::semantic::render::typescript) fn source_contract<'a>(
    inputs: NativeMemberInputs<'a>,
    role: ValueOperationRoleV1,
    selected: &'a TargetHelperBindingV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'a DeclSignature, SourceTypeRenderErrorV1> {
    let leaf = match role {
        ValueOperationRoleV1::Compare => "ORD/compare",
        ValueOperationRoleV1::Debug => "FMT/debug",
        _ => return Ok(&selected.declaration),
    };
    let mut source = None;
    let mut seen = false;
    for builtin in inputs.builtins {
        if owner
            .compare_bytes(builtin.leaf.as_bytes(), leaf.as_bytes())?
            .is_eq()
        {
            if seen {
                return owner.reject(rejected(E::DuplicateKey));
            }
            seen = true;
            source =
                Some(builtin.signature.ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference))
                })?);
        }
    }
    let Some(source) = source else {
        return Ok(&selected.declaration);
    };
    owner.with_wire(
        inputs.request,
        |k| {
            if !k.equal(&source.returns, &selected.declaration.returns)? {
                return Err(E::ProjectionMismatch);
            }
            if role == ValueOperationRoleV1::Debug {
                let (Some(expected), Some(actual)) = (
                    source.parameters.get(1),
                    selected.declaration.parameters.get(1),
                ) else {
                    return Err(E::ProjectionMismatch);
                };
                if !k.equal(&expected.ty, &actual.ty)? {
                    return Err(E::ProjectionMismatch);
                }
            }
            Ok(())
        },
        rejected,
    )?;
    Ok(source)
}

pub(in crate::semantic::render::typescript) fn receiver(
    source: &DeclSignature,
    id: TypeId,
    count: usize,
    role: ValueOperationRoleV1,
    inputs: NativeMemberInputs<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for parameter in source
        .parameters
        .iter()
        .take(if role == ValueOperationRoleV1::Compare {
            count
        } else {
            1
        })
    {
        match &parameter.ty {
            DeclType::Parameter(index) if (*index as usize) < source.type_parameters.len() => {}
            DeclType::SelfType => {}
            ty => {
                let reference = references::source(ty, inputs, owner)?;
                if !references::same(reference, R::Graph(id), owner)? {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
            }
        }
    }
    if role == ValueOperationRoleV1::Compare
        && !owner.with_wire(
            inputs.request,
            |k| k.equal(&source.parameters[0].ty, &source.parameters[1].ty),
            rejected,
        )?
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    Ok(())
}
