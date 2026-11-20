//! Borrowed substitution avoids provisional recursive reference owners on failure.
use super::super::{kernel::Kernel, *};
use super::key_index::KeyIndex;
use crate::semantic::target_types::TargetTypeRefV1;
use TargetResourceReadErrorV1 as E;
fn vector<T, U>(
    values: &[T],
    k: &mut Kernel<'_, '_>,
    mut convert: impl FnMut(&T, &mut Kernel<'_, '_>) -> Result<U, E>,
) -> Result<Vec<U>, E> {
    k.work
        .admit_items(values.len() as u64)
        .map_err(|_| E::Limit)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(values.len())
        .map_err(|_| E::Limit)?;
    for value in values {
        k.unit()?;
        output.push(convert(value, k)?);
    }
    Ok(output)
}
fn reference(
    value: &TargetTypeRefV1,
    map: &KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<DefinitionIdV1, E> {
    let key = k.key(value)?;
    map.get(&key, k.work)?.copied().ok_or(E::MissingReference)
}
fn identity(
    value: &ProjectedIdentityV1<TargetTypeRefV1>,
    map: &KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<ProjectedIdentityV1<DefinitionIdV1>, E> {
    k.work
        .admit_items(value.argument_order.len() as u64)
        .map_err(|_| E::Limit)?;
    if !crate::semantic::graph::nominal_arguments_valid(
        &value.argument_order,
        value.type_arguments.len(),
        value.const_arguments.len(),
    ) {
        return Err(E::GraphInvalid);
    }
    Ok(ProjectedIdentityV1 {
        declaration: k.copy(&value.declaration)?,
        type_arguments: vector(&value.type_arguments, k, |value, k| {
            reference(value, map, k)
        })?,
        const_arguments: k.copy(&value.const_arguments)?,
        argument_order: k.copy(&value.argument_order)?,
    })
}
fn field(
    value: &ProjectedFieldV1<TargetTypeRefV1>,
    map: &KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<ProjectedFieldV1<DefinitionIdV1>, E> {
    Ok(ProjectedFieldV1 {
        name: k.copy(&value.name)?,
        wire_name: k.copy(&value.wire_name)?,
        ty: reference(&value.ty, map, k)?,
        optional: value.optional,
        visibility: value.visibility,
        origin: value.origin,
    })
}
pub(in crate::semantic::target_resource) fn shape(
    value: &SupportTypeShapeV1,
    map: &KeyIndex<DefinitionIdV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<ResourceTypeShapeV1, E> {
    use ProjectedTypeShapeV1::*;
    Ok(match value {
        Scalar(kind) => Scalar(*kind),
        Tuple(values) => Tuple(vector(values, k, |value, k| reference(value, map, k))?),
        Array { element, length } => Array {
            element: reference(element, map, k)?,
            length: *length,
        },
        List(value) => List(reference(value, map, k)?),
        Map { key, value } => Map {
            key: reference(key, map, k)?,
            value: reference(value, map, k)?,
        },
        Set(value) => Set(reference(value, map, k)?),
        Option(value) => Option(reference(value, map, k)?),
        Nullable(value) => Nullable(reference(value, map, k)?),
        Presence(value) => Presence(reference(value, map, k)?),
        Result { ok, error } => Result {
            ok: reference(ok, map, k)?,
            error: reference(error, map, k)?,
        },
        Outcome { success, error } => Outcome {
            success: reference(success, map, k)?,
            error: reference(error, map, k)?,
        },
        Range(value) => Range(reference(value, map, k)?),
        Callable(value) => Callable(ProjectedCallableV1 {
            mode: value.mode,
            parameters: vector(&value.parameters, k, |value, k| {
                Ok(ProjectedParameterV1 {
                    ty: reference(&value.ty, map, k)?,
                    ownership: value.ownership,
                })
            })?,
            returns: reference(&value.returns, map, k)?,
            return_ownership: value.return_ownership,
            effects: k.copy(&value.effects)?,
        }),
        Record {
            identity: value,
            fields,
        } => Record {
            identity: identity(value, map, k)?,
            fields: vector(fields, k, |value, k| field(value, map, k))?,
        },
        Enum {
            identity: value,
            cases,
        } => Enum {
            identity: identity(value, map, k)?,
            cases: k.copy(cases)?,
        },
        Union {
            identity: value,
            tag,
            cases,
        } => Union {
            identity: identity(value, map, k)?,
            tag: k.copy(tag)?,
            cases: vector(cases, k, |value, k| {
                Ok(ProjectedUnionCaseV1 {
                    name: k.copy(&value.name)?,
                    tag: k.copy(&value.tag)?,
                    fields: vector(&value.fields, k, |value, k| field(value, map, k))?,
                    constructor_visibility: value.constructor_visibility,
                })
            })?,
        },
        Newtype {
            identity: value,
            underlying,
        } => Newtype {
            identity: identity(value, map, k)?,
            underlying: reference(underlying, map, k)?,
        },
        Task { success, error } => Task {
            success: reference(success, map, k)?,
            error: reference(error, map, k)?,
        },
        Resource(value) => Resource(k.copy(value)?),
        Stream { element, error } => Stream {
            element: reference(element, map, k)?,
            error: reference(error, map, k)?,
        },
        RuntimeToken { kind, resource } => RuntimeToken {
            kind: *kind,
            resource: match resource {
                Some(value) => Some(reference(value, map, k)?),
                None => None,
            },
        },
        Codec { value, profile } => Codec {
            value: reference(value, map, k)?,
            profile: *profile,
        },
        LibraryOpaque {
            identity: value,
            role,
            arguments,
            representation_contract,
        } => LibraryOpaque {
            identity: identity(value, map, k)?,
            role: *role,
            arguments: vector(arguments, k, |value, k| reference(value, map, k))?,
            representation_contract: k.copy(representation_contract)?,
        },
    })
}
/// Nominal support metadata must describe the concrete instance used as its key.
pub(in crate::semantic::target_resource) fn bind(
    reference: &TargetTypeRefV1,
    shape: &ResourceTypeShapeV1,
    map: &KeyIndex<DefinitionIdV1>,
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TargetTypeRefV1::Library {
        declaration,
        arguments,
    } = reference
    else {
        return Err(E::GraphInvalid);
    };
    use ProjectedTypeShapeV1::*;
    let identity = match shape {
        Record { identity, .. }
        | Enum { identity, .. }
        | Union { identity, .. }
        | Newtype { identity, .. }
        | LibraryOpaque { identity, .. } => identity,
        _ => return Ok(()),
    };
    super::super::graph::declarations::find(declarations, declaration, k)?;
    super::super::graph::declarations::find(declarations, &identity.declaration, k)?;
    if !k.equal(declaration, &identity.declaration)?
        || arguments.len() != identity.type_arguments.len()
    {
        return Err(E::GraphInvalid);
    }
    for (argument, expected) in arguments.iter().zip(&identity.type_arguments) {
        k.unit()?;
        if expected.0 as usize >= map.len() {
            return Err(E::MissingReference);
        }
        if self::reference(argument, map, k)? != *expected {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
