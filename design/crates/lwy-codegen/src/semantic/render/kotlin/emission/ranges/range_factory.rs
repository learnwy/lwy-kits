//! Factory-only storage for the immutable, kind-preserving Range wrapper.
use crate::semantic::render::kotlin::emission_ir::{
    DeclarationDraft, KotlinContextV1, KotlinResultV1,
};
use crate::semantic::render::kotlin::{shape, text::Text};
use crate::semantic::{
    graph::*,
    request::ByteRange,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::kotlin::emission) fn source(
    out: &mut Text,
    id: TypeId,
    unit: TypeId,
    path: &str,
    plan: &TargetPackagePlanV1,
    records: &mut Vec<DeclarationDraft>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("internal fun ", k)?;
    shape::ty(out, id, k)?;
    out.push("_storageWitness(): ValueWitness<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = ", k)?;
    shape::ty(out, id, k)?;
    out.push(".witness().representation({ _, value -> ", k)?;
    shape::ty(out, id, k)?;
    out.push(".fromOwner(value) }, { it.owner })\n", k)?;
    for (suffix, role, argument, returns, returned, context, result) in [
        (
            "_clone",
            ValueOperationRoleV1::Clone,
            Ownership::Borrow,
            id,
            ReturnOwnership::Owned,
            KotlinContextV1::Store,
            KotlinResultV1::Call,
        ),
        (
            "_release",
            ValueOperationRoleV1::Release,
            Ownership::Own,
            unit,
            ReturnOwnership::Value,
            KotlinContextV1::None,
            KotlinResultV1::Release,
        ),
    ] {
        k.unit()?;
        let target = super::index::target(id, suffix, path, None, plan, k)?;
        let start = out.position();
        out.push("public fun ", k)?;
        out.push(&target.name, k)?;
        out.push("(", k)?;
        let mut witnesses = Vec::new();
        if context == KotlinContextV1::Store {
            out.push("store: ValueStore, witness: ValueWitness<", k)?;
            shape::ty(out, id, k)?;
            out.push(">, ", k)?;
            k.admit_items(1)?;
            witnesses.try_reserve_exact(1).map_err(|_| E::Limit)?;
            witnesses.push(id);
        }
        out.push("value: ", k)?;
        shape::ty(out, id, k)?;
        if role == ValueOperationRoleV1::Clone {
            out.push("): Call<", k)?;
            shape::ty(out, id, k)?;
            out.push("> = witness.copyValue(store, value)\n", k)?;
        } else {
            // Range wrappers own no lease; their cell's APP root is retired by the cell.
            out.push("): Verdict<LUnit, Misuse> = Verdict.Ok(LUnit)\n", k)?;
        }
        let mut parameters = Vec::new();
        let mut ownership = Vec::new();
        k.admit_items(3)?;
        parameters.try_reserve_exact(1).map_err(|_| E::Limit)?;
        ownership.try_reserve_exact(1).map_err(|_| E::Limit)?;
        records.try_reserve(1).map_err(|_| E::Limit)?;
        parameters.push(TargetParameterV1 {
            r#type: TargetTypeRefV1::Graph(id),
            ownership: argument,
        });
        ownership.push(argument);
        records.push(DeclarationDraft {
            operation: TypeOperationV1 {
                type_id: id,
                role,
                member: None,
                target,
                signature: ConcreteTargetSignatureV1 {
                    context: if context == KotlinContextV1::Store {
                        TargetContextV1::Call
                    } else {
                        TargetContextV1::None
                    },
                    parameters,
                    returns: TargetTypeRefV1::Graph(returns),
                    return_ownership: returned,
                    convention: TargetConventionV1::Leaf,
                },
                visibility: TargetVisibilityV1::Public,
                ownership,
                return_ownership: returned,
            },
            span: ByteRange {
                start,
                end: out.position(),
            },
            witnesses,
            construction: None,
            context,
            result,
        });
    }
    Ok(())
}

pub(in crate::semantic::render::kotlin::emission) fn declarations(
    bytes: &[u8],
    records: Vec<DeclarationDraft>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<crate::semantic::render::kotlin::emission_ir::Declaration>, E> {
    let content = k.digest(bytes).map_err(|_| E::Limit)?;
    let mut declarations = Vec::new();
    k.admit_items(records.len() as u64)?;
    declarations
        .try_reserve_exact(records.len())
        .map_err(|_| E::Limit)?;
    for record in records {
        k.unit()?;
        declarations.push(crate::semantic::render::kotlin::emission_ir::Declaration {
            operation: record.operation,
            span: record.span,
            artifact: k.copy(&content)?,
            context: record.context,
            witnesses: record.witnesses,
            result: record.result,
            construction: None,
            invocation: None,
        });
    }
    Ok(declarations)
}
