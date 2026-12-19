//! Active admission check for the ordinary non-factory Kotlin representation.
//!
//! `emission::emit` calls [`admit`] on the ordinary path. When a factory is supplied, the
//! declarations added for factory-supported nodes are owned by the factory writer and do not
//! pass through this check.
use super::nested_range;
use crate::semantic::render::kotlin::{driver, shape};
use crate::semantic::{
    graph::*, request::*, target_resource::wire::closed_wire::Kernel, validate::*,
};

pub(in crate::semantic::render::kotlin::emission) fn admit(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    unit: Option<TypeId>,
    bindings: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    let message = if !node.derives.is_empty() {
        "Derived Kotlin operations require a selected implementation"
    } else if let TypeShape::Scalar(kind) = node.shape {
        match shape::scalar(kind) {
            Some(scalar) if !scalar.owned || unit.is_some() => return Ok(()),
            Some(_) => "Include the Unit graph node to index the owned scalar release operation",
            None => "This Kotlin scalar has no admitted representation",
        }
    } else if let TypeShape::Array { element, length } = node.shape {
        if length > shape::ARRAY_ARITY {
            "Kotlin fixed arrays support at most 16 explicit constructor operands"
        } else if unit.is_none() {
            "Include the Unit graph node to index the owned array release operation"
        } else if !shape::witness_supported(
            &request.graph.nodes,
            element,
            0,
            shape::WitnessUse::Value,
            k,
        )
        .map_err(driver::wire_error)?
        {
            "Kotlin fixed array element needs an exact public APP witness"
        } else {
            return Ok(());
        }
    } else if let Some(aggregate) = shape::aggregate(&node.shape) {
        if let Some(key) = shape::key(&node.shape) {
            let key = shape::find(&request.graph.nodes, key, k).map_err(driver::wire_error)?;
            if !shape::witness_supported(&request.graph.nodes, key.id, 0, shape::WitnessUse::Key, k)
                .map_err(driver::wire_error)?
            {
                return Err(driver::reject(
                    ValidationIssue::Kind,
                    RenderRejectCode::ContractMismatch,
                    "Kotlin keyed collections require an admitted APP Eq/Hash witness for the key and each child",
                    Some(key.origin),
                ));
            }
        }
        let nested = nested_range::plan(request, node, bindings, k).map_err(driver::wire_error)?;
        let mut supported = true;
        for (index, child) in aggregate.children.into_iter().flatten().enumerate() {
            if nested.is_some_and(|nested| nested.carrier[index]) {
                continue;
            }
            supported &= shape::witness_supported(
                &request.graph.nodes,
                child,
                0,
                shape::WitnessUse::Value,
                k,
            )
            .map_err(driver::wire_error)?;
        }
        if !supported {
            "Kotlin aggregate child needs an exact public APP witness within the supported nesting depth"
        } else if unit.is_none() {
            "Include the Unit graph node to index the owned aggregate release operation"
        } else {
            return Ok(());
        }
    } else {
        "This Kotlin shape has no admitted ordinary binding"
    };
    Err(driver::reject(
        ValidationIssue::Kind,
        RenderRejectCode::ContractMismatch,
        message,
        Some(node.origin),
    ))
}
