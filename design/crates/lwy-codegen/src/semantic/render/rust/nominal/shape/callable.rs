//! Emit the original callable schema edges before Store registration seals them.
use super::*;
use crate::semantic::{
    graph::*,
    render::rust::{names, text::Text},
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

fn ownership(value: Ownership) -> &'static str {
    match value {
        Ownership::Value => "CallableOwnership::Value",
        Ownership::Borrow => "CallableOwnership::Borrow",
        Ownership::Own => "CallableOwnership::Own",
    }
}
pub(super) fn declare(node: &TypeNode, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let TypeShape::Callable(signature) = &node.shape else {
        return Ok(());
    };
    out.push("let q", k)?;
    out.unsigned(u64::from(node.id.0), k)?;
    out.push(" = host!(schema.callable::<", k)?;
    out.push(&names::ty(node.id, k)?, k)?;
    out.push("Marker>(work, SignatureSpec {mode: CallMode::", k)?;
    out.push(
        match signature.mode {
            CallMode::Sync => "Sync",
            CallMode::Async => "Async",
        },
        k,
    )?;
    out.push(", parameters: &[", k)?;
    for parameter in &signature.parameters {
        out.push(ownership(parameter.ownership), k)?;
        out.push(",", k)?;
    }
    out.push("], result: ", k)?;
    out.push(
        ownership(match signature.return_ownership {
            ReturnOwnership::Value => Ownership::Value,
            ReturnOwnership::Owned => Ownership::Own,
        }),
        k,
    )?;
    out.push(", effects: &[", k)?;
    for effect in &signature.effects {
        out.push("CallableEffect{interface:", k)?;
        out.literal(&effect.interface_id, k)?;
        out.push(",version:", k)?;
        out.unsigned(u64::from(effect.version), k)?;
        out.push(",operation:", k)?;
        out.literal(&effect.operation, k)?;
        out.push("},", k)?;
    }
    out.push("]}));\n", k)
}

pub(super) fn edges(
    r: &TypeEmissionRequest,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for node in &r.graph.nodes {
        k.unit()?;
        let TypeShape::Callable(signature) = &node.shape else {
            continue;
        };
        for (index, parameter) in signature.parameters.iter().enumerate() {
            out.push("host!(schema.callable_parameter(work,&q", k)?;
            out.unsigned(u64::from(node.id.0), k)?;
            out.push(",", k)?;
            out.unsigned(index as u64, k)?;
            out.push(",&s", k)?;
            out.unsigned(u64::from(parameter.ty.0), k)?;
            out.push("));\n", k)?;
        }
        out.push("host!(schema.callable_result(work,&q", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push(",&s", k)?;
        out.unsigned(u64::from(signature.returns.0), k)?;
        out.push("));\n", k)?;
    }
    Ok(())
}
