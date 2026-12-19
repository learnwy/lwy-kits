//! Direct product/sum construction comes from checked shapes, including affine envelopes.
use super::model::ConstructorArguments;
#[cfg(test)]
use super::model::ConstructorPlan;
use crate::semantic::graph::{ScalarKind, TypeShape};
#[cfg(test)]
use crate::semantic::render::typescript::{
    builtin_sums,
    representation::{self, StorageIr},
};
#[cfg(test)]
use crate::semantic::{
    graph::ReturnOwnership,
    target_resource::{
        CheckedTargetGraphV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
    target_types::ValueOperationRoleV1 as R,
};

/// Builtin products share their construction contract with admission checks.
pub(in crate::semantic::render::typescript) fn builtin_product_constructor(
    shape: &TypeShape,
) -> Option<ConstructorArguments<'_>> {
    match shape {
        TypeShape::Scalar(ScalarKind::Unit) => Some(ConstructorArguments::Empty),
        TypeShape::Tuple(values) => Some(ConstructorArguments::Tuple(values)),
        _ => None,
    }
}

#[cfg(test)]
pub(in crate::semantic::render::typescript) fn direct_constructors<'a>(
    graph: CheckedTargetGraphV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<ConstructorPlan<'a>>, E> {
    let request = graph.request();
    let storage = representation::type_ir_from_graph(graph, k)?;
    let mut count = 0usize;
    for node in &request.graph.nodes {
        k.unit()?;
        let constructors = if builtin_product_constructor(&node.shape).is_some() {
            1
        } else {
            match &node.shape {
                TypeShape::Record { .. } | TypeShape::Newtype { .. } => 1,
                TypeShape::Enum { cases, .. } => cases.len(),
                TypeShape::Union { cases, .. } => cases.len(),
                _ => builtin_sums::required(&node.shape).len(),
            }
        };
        count = count.checked_add(constructors).ok_or(E::Limit)?;
    }
    k.admit_items(count as u64).map_err(|_| E::Limit)?;
    let mut plans = Vec::new();
    plans.try_reserve_exact(count).map_err(|_| E::Limit)?;
    for (node, storage) in request.graph.nodes.iter().zip(&storage) {
        k.unit()?;
        let return_ownership = if matches!(storage.storage, StorageIr::OwnedSum(_)) {
            ReturnOwnership::Owned
        } else {
            ReturnOwnership::Value
        };
        let mut append = |role, member, arguments| {
            plans.push(ConstructorPlan {
                node,
                role,
                member,
                arguments,
                return_ownership,
            });
        };
        if let Some(arguments) = builtin_product_constructor(&node.shape) {
            append(R::Make, None, arguments);
            continue;
        }
        match &node.shape {
            TypeShape::Record { fields, .. } => {
                append(R::Make, None, ConstructorArguments::Fields(fields))
            }
            TypeShape::Newtype { underlying, .. } => {
                append(R::Make, None, ConstructorArguments::Value(*underlying))
            }
            TypeShape::Enum { cases, .. } => {
                for case in cases {
                    k.unit()?;
                    append(
                        R::CaseMake,
                        Some(case.name.as_str()),
                        ConstructorArguments::Empty,
                    );
                }
            }
            TypeShape::Union { cases, .. } => {
                for case in cases {
                    k.unit()?;
                    append(
                        R::CaseMake,
                        Some(case.name.as_str()),
                        ConstructorArguments::Fields(&case.fields),
                    );
                }
            }
            TypeShape::Option(value) | TypeShape::Nullable(value) | TypeShape::Presence(value) => {
                for (index, name) in builtin_sums::required(&node.shape).iter().enumerate() {
                    k.unit()?;
                    append(
                        R::CaseMake,
                        Some(*name),
                        if index == 0 {
                            ConstructorArguments::Empty
                        } else {
                            ConstructorArguments::Value(*value)
                        },
                    );
                }
            }
            TypeShape::Result { ok, error } | TypeShape::Outcome { success: ok, error } => {
                for (index, name) in builtin_sums::required(&node.shape).iter().enumerate() {
                    k.unit()?;
                    let arguments = match index {
                        0 => ConstructorArguments::Value(*ok),
                        1 => ConstructorArguments::Value(*error),
                        _ => ConstructorArguments::Empty,
                    };
                    append(R::CaseMake, Some(*name), arguments);
                }
            }
            _ => {}
        }
    }
    Ok(plans)
}
