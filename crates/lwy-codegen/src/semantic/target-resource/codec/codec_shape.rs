//! Schema shape and frozen legacy-profile projection laws.
use super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use crate::semantic::{codec_plan::*, graph::*};
use std::collections::BTreeMap;
fn fields(
    fields: &[RenderedField],
    ids: &BTreeMap<TypeId, SchemaId>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<SchemaField>, E> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(fields.len())
        .map_err(|_| E::Limit)?;
    for field in fields {
        k.unit()?;
        output.push(SchemaField {
            wire_name: k.copy(&field.wire_name)?,
            child: *ids.get(&field.ty).ok_or(E::MissingReference)?,
            presence: if field.optional {
                FieldPresence::Optional
            } else {
                FieldPresence::Required
            },
        });
    }
    Ok(output)
}
pub(in crate::semantic::target_resource) fn project(
    node: &TypeNode,
    ids: &BTreeMap<TypeId, SchemaId>,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    k: &mut Kernel<'_, '_>,
) -> Result<SchemaNode, E> {
    let name = if let Some(identity) = node.shape.identity() {
        let mut length = identity
            .declaration
            .declaration_path
            .len()
            .saturating_sub(1);
        for part in &identity.declaration.declaration_path {
            k.ident(part)?;
            length = length.checked_add(part.len()).ok_or(E::Limit)?;
        }
        k.work.admit_items(length as u64).map_err(|_| E::Limit)?;
        let mut name = String::new();
        name.try_reserve_exact(length).map_err(|_| E::Limit)?;
        for (index, part) in identity.declaration.declaration_path.iter().enumerate() {
            if index != 0 {
                k.unit()?;
                name.push('.');
            }
            for byte in part.bytes() {
                k.unit()?;
                name.push(char::from(byte));
            }
        }
        name
    } else {
        String::new()
    };
    use TypeShape::*;
    Ok(match &node.shape {
        Scalar(ScalarKind::Never) => SchemaNode::Never,
        Scalar(kind) => SchemaNode::Scalar(*kind),
        Tuple(values) => {
            let mut output = Vec::new();
            output
                .try_reserve_exact(values.len())
                .map_err(|_| E::Limit)?;
            for value in values {
                k.unit()?;
                output.push(ids[value]);
            }
            SchemaNode::Tuple(output)
        }
        Array { element, length } => SchemaNode::Array {
            element: ids[element],
            length: Some(*length),
        },
        List(value) => SchemaNode::Array {
            element: ids[value],
            length: None,
        },
        Map { key, value } => SchemaNode::Map {
            key: ids[key],
            value: ids[value],
            representation: if matches!(nodes[key].shape, Scalar(ScalarKind::String)) {
                MapRepresentation::StringObject
            } else {
                MapRepresentation::EntryArray
            },
        },
        Set(value) => SchemaNode::Set(ids[value]),
        Option(value) => SchemaNode::Option(ids[value]),
        Nullable(value) => SchemaNode::Nullable(ids[value]),
        Presence(value) => SchemaNode::Presence(ids[value]),
        Result { ok, error } => SchemaNode::Result {
            ok: ids[ok],
            error: ids[error],
        },
        Outcome { success, error } => SchemaNode::Outcome {
            success: ids[success],
            error: ids[error],
        },
        Record { fields: items, .. } => SchemaNode::Record {
            name,
            fields: fields(items, ids, k)?,
        },
        Enum { cases, .. } => {
            let mut wire_values = Vec::new();
            wire_values
                .try_reserve_exact(cases.len())
                .map_err(|_| E::Limit)?;
            for case in cases {
                k.unit()?;
                wire_values.push(k.copy(&case.wire_name)?);
            }
            SchemaNode::Enum { name, wire_values }
        }
        Union { tag, cases, .. } => {
            let mut output = Vec::new();
            output
                .try_reserve_exact(cases.len())
                .map_err(|_| E::Limit)?;
            for case in cases {
                k.unit()?;
                output.push(SchemaCase {
                    tag: k.copy(&case.tag)?,
                    payload: fields(&case.fields, ids, k)?,
                });
            }
            SchemaNode::Union {
                name,
                tag: k.copy(tag)?,
                cases: output,
            }
        }
        Newtype { underlying, .. } => SchemaNode::Newtype {
            name,
            underlying: ids[underlying],
        },
        _ => return Err(E::ProjectionMismatch),
    })
}
pub(in crate::semantic::target_resource) fn legacy(
    node: &TypeNode,
    nodes: &BTreeMap<TypeId, &TypeNode>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    use TypeShape::*;
    if node.shape.identity().is_some_and(|identity| {
        !identity.type_arguments.is_empty() || !identity.const_arguments.is_empty()
    }) {
        return Err(E::ProjectionMismatch);
    }
    match &node.shape {
        Scalar(ScalarKind::String | ScalarKind::Bool | ScalarKind::Int32 | ScalarKind::Float64)
        | List(_)
        | Nullable(_) => {}
        Map { key, .. } if matches!(nodes[key].shape, Scalar(ScalarKind::String)) => {}
        Record { .. } | Union { .. } => {
            for group in node.shape.field_groups_iter() {
                for field in group {
                    k.unit()?;
                    if field.visibility != Visibility::Public
                        || !k.equal(&field.name, &field.wire_name)?
                        || (field.optional
                            && matches!(
                                nodes[&field.ty].shape,
                                Nullable(_) | Scalar(ScalarKind::Json)
                            ))
                    {
                        return Err(E::ProjectionMismatch);
                    }
                }
            }
        }
        Enum { cases, .. } => {
            for case in cases {
                k.unit()?;
                if case.constructor_visibility != Visibility::Public
                    || !k.equal(&case.name, &case.wire_name)?
                {
                    return Err(E::ProjectionMismatch);
                }
            }
        }
        _ => return Err(E::ProjectionMismatch),
    }
    if let Union { cases, .. } = &node.shape {
        for case in cases {
            k.unit()?;
            if case.constructor_visibility != Visibility::Public
                || !k.equal(&case.name, &case.tag)?
            {
                return Err(E::ProjectionMismatch);
            }
        }
    }
    Ok(())
}
