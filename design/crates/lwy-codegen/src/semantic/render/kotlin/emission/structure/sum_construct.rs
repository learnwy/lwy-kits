//! Concrete owned builtin sum constructors with explicit, original child witnesses.
use super::sum;
use crate::semantic::render::kotlin::{
    shape,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::ByteRange,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::kotlin::emission) fn source(
    out: &mut Text,
    node: &TypeNode,
    nodes: &[TypeNode],
    path: &str,
    plan: &TargetPackagePlanV1,
    result: &mut Vec<crate::semantic::render::kotlin::emission_ir::DeclarationDraft>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let (owner, carrier, children) = match node.shape {
        TypeShape::Option(t) => ("LOwnedOption", "LOption", [Some(t), None]),
        TypeShape::Presence(t) => ("LOwnedPresence", "LPresence", [Some(t), None]),
        TypeShape::Nullable(t) => ("LOwnedNullable", "LNullable", [Some(t), None]),
        TypeShape::Result { ok, error } => ("LOwnedResult", "LResult", [Some(ok), Some(error)]),
        TypeShape::Outcome { success, error } => {
            ("LOwnedOutcome", "LOutcome", [Some(success), Some(error)])
        }
        _ => return Ok(()),
    };
    for case in sum::cases(&node.shape).into_iter().flatten() {
        k.unit()?;
        let suffix = text::string(k, |out, k| {
            out.push("_make", k)?;
            out.push(case.method, k)
        })?;
        let target = crate::semantic::render::kotlin::emission::ranges::index::target(
            node.id, &suffix, path, None, plan, k,
        )?;
        let start = out.position();
        out.push("public fun ", k)?;
        out.push(&target.name, k)?;
        out.push("(store: ValueStore", k)?;
        let mut witnesses = Vec::new();
        k.admit_items(2)?;
        witnesses.try_reserve_exact(2).map_err(|_| E::Limit)?;
        for (index, child) in children.into_iter().flatten().enumerate() {
            k.unit()?;
            out.push(", w", k)?;
            out.unsigned(index as u64, k)?;
            out.push(": ValueWitness<", k)?;
            shape::ty(out, child, k)?;
            out.push(">", k)?;
            witnesses.push(child);
        }
        let mut parameters = Vec::new();
        let mut ownership = Vec::new();
        if let Some(payload) = case.payload {
            out.push(", value: ", k)?;
            shape::ty(out, payload, k)?;
            let mode = if shape::owned(&shape::find(nodes, payload, k)?.shape) {
                Ownership::Borrow
            } else {
                Ownership::Value
            };
            k.admit_items(2)?;
            parameters.try_reserve_exact(1).map_err(|_| E::Limit)?;
            ownership.try_reserve_exact(1).map_err(|_| E::Limit)?;
            parameters.push(TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(payload),
                ownership: mode,
            });
            ownership.push(mode);
        }
        out.push("): Call<", k)?;
        shape::ty(out, node.id, k)?;
        out.push("> = ", k)?;
        out.push(owner, k)?;
        out.push(".make(store", k)?;
        for index in 0..witnesses.len() {
            k.unit()?;
            out.push(", w", k)?;
            out.unsigned(index as u64, k)?;
        }
        out.push(", ", k)?;
        out.push(carrier, k)?;
        out.push(".", k)?;
        out.push(
            if case.payload.is_some() {
                case.member
            } else {
                case.method
            },
            k,
        )?;
        if case.payload.is_some() {
            out.push("(value)", k)?;
        }
        out.push(")\n", k)?;
        k.admit_items(1)?;
        result.try_reserve(1).map_err(|_| E::Limit)?;
        result.push(
            crate::semantic::render::kotlin::emission_ir::DeclarationDraft {
                operation: TypeOperationV1 {
                    type_id: node.id,
                    role: ValueOperationRoleV1::CaseMake,
                    member: Some(text::string(k, |out, k| out.push(case.member, k))?),
                    target,
                    signature: ConcreteTargetSignatureV1 {
                        context: TargetContextV1::Call,
                        parameters,
                        returns: TargetTypeRefV1::Graph(node.id),
                        return_ownership: ReturnOwnership::Owned,
                        convention: TargetConventionV1::Leaf,
                    },
                    visibility: TargetVisibilityV1::Public,
                    ownership,
                    return_ownership: ReturnOwnership::Owned,
                },
                witnesses,
                construction: None,
                context: crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Store,
                result: crate::semantic::render::kotlin::emission_ir::KotlinResultV1::Call,
                span: ByteRange {
                    start,
                    end: out.position(),
                },
            },
        );
    }
    Ok(())
}
