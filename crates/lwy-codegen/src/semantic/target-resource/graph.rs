//! Controlled graph checks shared by resource admission and source metadata planning.
use super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use crate::semantic::graph::*;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn references(
    shape: &TypeShape,
    payload: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<TypeId>, E> {
    use TypeShape::*;
    let mut count = match shape {
        Scalar(_) | Resource(_) | Enum { .. } => 0,
        Tuple(values) => values.len(),
        Map { .. } | Result { .. } | Outcome { .. } | Task { .. } | Stream { .. } => 2,
        Callable(call) => call.parameters.len().checked_add(1).ok_or(E::Limit)?,
        Record { fields, .. } => fields.len(),
        Union { cases, .. } => {
            let mut count = 0usize;
            for case in cases {
                k.unit()?;
                count = count.checked_add(case.fields.len()).ok_or(E::Limit)?;
            }
            count
        }
        RuntimeToken { resource, .. } => usize::from(resource.is_some()),
        LibraryOpaque { arguments, .. } => arguments.len(),
        _ => 1,
    };
    if !payload {
        if let Some(identity) = shape.identity() {
            count = count
                .checked_add(identity.type_arguments.len())
                .ok_or(E::Limit)?;
        }
    }
    k.work
        .admit_items(u64::try_from(count).map_err(|_| E::Limit)?)
        .map_err(|_| E::Limit)?;
    let mut refs = Vec::new();
    refs.try_reserve_exact(count).map_err(|_| E::Limit)?;
    let mut add = |id: TypeId| -> std::result::Result<(), E> {
        k.unit()?;
        refs.push(id);
        Ok(())
    };
    match shape {
        Scalar(_) | Resource(_) | Enum { .. } => {}
        Tuple(values) => {
            for id in values {
                add(*id)?;
            }
        }
        Array { element, .. }
        | List(element)
        | Set(element)
        | Option(element)
        | Nullable(element)
        | Presence(element)
        | Range(element)
        | Newtype {
            underlying: element,
            ..
        }
        | Codec { value: element, .. } => add(*element)?,
        Map { key, value } => {
            add(*key)?;
            add(*value)?;
        }
        Result { ok, error } => {
            add(*ok)?;
            add(*error)?;
        }
        Outcome { success, error } | Task { success, error } => {
            add(*success)?;
            add(*error)?;
        }
        Stream { element, error } => {
            add(*element)?;
            add(*error)?;
        }
        Callable(call) => {
            for parameter in &call.parameters {
                add(parameter.ty)?;
            }
            add(call.returns)?;
        }
        Record { fields, .. } => {
            for field in fields {
                add(field.ty)?;
            }
        }
        Union { cases, .. } => {
            for case in cases {
                for field in &case.fields {
                    add(field.ty)?;
                }
            }
        }
        RuntimeToken { resource, .. } => {
            if let Some(resource) = resource {
                add(*resource)?;
            }
        }
        LibraryOpaque { arguments, .. } => {
            for argument in arguments {
                add(*argument)?;
            }
        }
    }
    if !payload {
        if let Some(identity) = shape.identity() {
            for id in &identity.type_arguments {
                add(*id)?;
            }
        }
    }
    Ok(refs)
}
pub(super) fn rewrite(
    shape: &mut TypeShape,
    map: &BTreeMap<TypeId, TypeId>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut replace = |id: &mut TypeId| -> std::result::Result<(), E> {
        k.unit()?;
        *id = *map.get(id).ok_or(E::MissingReference)?;
        Ok(())
    };
    use TypeShape::*;
    match shape {
        Scalar(_) | Resource(_) => {}
        Tuple(values) => {
            for id in values {
                replace(id)?;
            }
        }
        Array { element, .. }
        | List(element)
        | Set(element)
        | Option(element)
        | Nullable(element)
        | Presence(element)
        | Range(element)
        | Newtype {
            underlying: element,
            ..
        }
        | Codec { value: element, .. } => replace(element)?,
        Map { key, value } => {
            replace(key)?;
            replace(value)?;
        }
        Result { ok, error } => {
            replace(ok)?;
            replace(error)?;
        }
        Outcome { success, error } | Task { success, error } => {
            replace(success)?;
            replace(error)?;
        }
        Stream { element, error } => {
            replace(element)?;
            replace(error)?;
        }
        Callable(call) => {
            for parameter in &mut call.parameters {
                replace(&mut parameter.ty)?;
            }
            replace(&mut call.returns)?;
        }
        Record { fields, .. } => {
            for field in fields {
                replace(&mut field.ty)?;
            }
        }
        Union { cases, .. } => {
            for case in cases {
                for field in &mut case.fields {
                    replace(&mut field.ty)?;
                }
            }
        }
        RuntimeToken { resource, .. } => {
            if let Some(resource) = resource {
                replace(resource)?;
            }
        }
        LibraryOpaque { arguments, .. } => {
            for argument in arguments {
                replace(argument)?;
            }
        }
        Enum { .. } => {}
    }
    let identity = match shape {
        Record { identity, .. }
        | Enum { identity, .. }
        | Union { identity, .. }
        | Newtype { identity, .. }
        | LibraryOpaque { identity, .. } => Some(identity),
        _ => None,
    };
    if let Some(identity) = identity {
        for id in &mut identity.type_arguments {
            replace(id)?;
        }
    }
    Ok(())
}
pub(super) fn fixed_integer(kind: ScalarKind) -> bool {
    matches!(
        kind,
        ScalarKind::Int8
            | ScalarKind::Int16
            | ScalarKind::Int32
            | ScalarKind::Int64
            | ScalarKind::UInt8
            | ScalarKind::UInt16
            | ScalarKind::UInt32
            | ScalarKind::UInt64
    )
}
pub(super) fn validate(
    nodes: &[TypeNode],
    origins: &BTreeSet<OriginId>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut by_id = BTreeMap::new();
    for node in nodes {
        k.unit()?;
        if by_id.insert(node.id, node).is_some() {
            return Err(E::DuplicateKey);
        }
    }
    let mut nominal: Vec<(Vec<u8>, (usize, usize))> = Vec::new();
    nominal
        .try_reserve_exact(nodes.len())
        .map_err(|_| E::Limit)?;
    for node in nodes {
        k.unit()?;
        if !origins.contains(&node.origin) {
            return Err(E::MissingReference);
        }
        for reference in references(&node.shape, false, k)? {
            if !by_id.contains_key(&reference) {
                return Err(E::MissingReference);
            }
        }
        if let Some(identity) = node.shape.identity() {
            let key = k.key(&identity.declaration)?;
            let arity = (
                identity.type_arguments.len(),
                identity.const_arguments.len(),
            );
            for (old, prior) in &nominal {
                if k.work
                    .compare_bytes(old, &key)
                    .map_err(|_| E::Limit)?
                    .is_eq()
                    && *prior != arity
                {
                    return Err(E::GraphInvalid);
                }
            }
            nominal.push((key, arity));
            let expected = match node.shape {
                TypeShape::Record { .. } => Some(DeclarationKind::Record),
                TypeShape::Enum { .. } => Some(DeclarationKind::Enum),
                TypeShape::Union { .. } => Some(DeclarationKind::Union),
                TypeShape::Newtype { .. } => Some(DeclarationKind::Newtype),
                _ => None,
            };
            if expected.is_some_and(|expected| identity.declaration.kind != expected) {
                return Err(E::GraphInvalid);
            }
        }
        for group in node.shape.field_groups_iter() {
            k.order(group, |field| &field.name)?;
            k.order(group, |field| &field.wire_name)?;
            for field in group {
                k.unit()?;
                k.ident(&field.name)?;
                if !origins.contains(&field.origin) {
                    return Err(E::MissingReference);
                }
                if field.optional && matches!(by_id[&field.ty].shape, TypeShape::Presence(_)) {
                    return Err(E::GraphInvalid);
                }
            }
        }
        use TypeShape::*;
        match &node.shape {
            Nullable(start) => {
                let mut current = *start;
                let mut seen = BTreeSet::new();
                while seen.insert(current) {
                    k.unit()?;
                    match &by_id[&current].shape {
                        Nullable(_) | Scalar(ScalarKind::Json) => return Err(E::GraphInvalid),
                        Newtype { underlying, .. } => current = *underlying,
                        _ => break,
                    }
                }
            }
            Range(integer) => {
                if !matches!(by_id[integer].shape,Scalar(kind) if fixed_integer(kind)) {
                    return Err(E::GraphInvalid);
                }
            }
            Resource(symbol) => {
                if symbol.kind != DeclarationKind::ResourceKind {
                    return Err(E::GraphInvalid);
                }
            }
            RuntimeToken {
                resource: Some(resource),
                ..
            } => {
                if !matches!(by_id[resource].shape, Resource(_)) {
                    return Err(E::GraphInvalid);
                }
            }
            Enum { cases, .. } => {
                k.order(cases, |case| &case.name)?;
                k.order(cases, |case| &case.wire_name)?;
                for case in cases {
                    k.ident(&case.name)?;
                }
            }
            Union { cases, tag, .. } => {
                k.order(cases, |case| &case.name)?;
                k.order(cases, |case| &case.tag)?;
                for case in cases {
                    k.ident(&case.name)?;
                    for field in &case.fields {
                        if k.equal(&field.wire_name, tag)? {
                            return Err(E::GraphInvalid);
                        }
                    }
                }
            }
            Callable(call) => {
                k.order(&call.effects, |operation| operation)?;
            }
            _ => {}
        }
        k.order(&node.derives, |derive| &derive.protocol)?;
        for derive in &node.derives {
            k.unit()?;
            if !matches!(
                derive.protocol.as_str(),
                "Eq" | "Hash" | "Ord" | "StateData" | "Debug" | "Serializable"
            ) || (derive.protocol == "Serializable") != derive.codec_profile.is_some()
            {
                return Err(E::GraphInvalid);
            }
            if derive.protocol == "Serializable" {
                continue;
            }
            let mut pending = super::wire_stack::Stack::new();
            pending.push(node.id);
            let mut seen = BTreeSet::new();
            while let Some(id) = pending.pop() {
                k.unit()?;
                if !seen.insert(id) {
                    continue;
                }
                let shape = &by_id[&id].shape;
                if matches!(
                    shape,
                    Task { .. }
                        | Resource(_)
                        | Stream { .. }
                        | RuntimeToken { .. }
                        | LibraryOpaque { .. }
                ) || (derive.protocol != "Debug"
                    && matches!(
                        shape,
                        Callable(_) | Codec { .. } | Scalar(ScalarKind::Regex)
                    ))
                    || (derive.protocol == "Ord"
                        && matches!(
                            shape,
                            Range(_) | Map { .. } | Set(_) | Scalar(ScalarKind::Json)
                        ))
                {
                    return Err(E::GraphInvalid);
                }
                for id in references(shape, true, k)? {
                    k.unit()?;
                    pending.push(id);
                }
            }
        }
    }
    super::topology::validate(nodes, k)
}
