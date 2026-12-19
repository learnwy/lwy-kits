//! Empty-list Make uses the actual ordinary sequence owner and exact element witness.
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
    node: &TypeNode,
    path: &str,
    plan: &TargetPackagePlanV1,
    records: &mut Vec<DeclarationDraft>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::List(element) = node.shape else {
        return Ok(());
    };
    let target = crate::semantic::render::kotlin::emission::ranges::index::target(
        node.id, "_make", path, None, plan, k,
    )?;
    let start = out.position();
    out.push("public fun ", k)?;
    out.push(&target.name, k)?;
    out.push("(store: ValueStore, element: ValueWitness<", k)?;
    shape::ty(out, element, k)?;
    out.push(">): Call<", k)?;
    shape::ty(out, node.id, k)?;
    out.push("> = when (val opened = SequenceConstruction.begin(store, element, 0uL)) {\n    is Call.Halted -> opened\n    is Call.Completed -> try { opened.value.finishList() } finally { opened.value.close() }\n}\n", k)?;
    let mut witnesses = Vec::new();
    k.admit_items(2)?;
    witnesses.try_reserve_exact(1).map_err(|_| E::Limit)?;
    witnesses.push(element);
    records.try_reserve(1).map_err(|_| E::Limit)?;
    records.push(DeclarationDraft {
        operation: TypeOperationV1 {
            type_id: node.id,
            role: ValueOperationRoleV1::Make,
            member: None,
            target,
            signature: ConcreteTargetSignatureV1 {
                context: TargetContextV1::Call,
                parameters: Vec::new(),
                returns: TargetTypeRefV1::Graph(node.id),
                return_ownership: ReturnOwnership::Owned,
                convention: TargetConventionV1::Leaf,
            },
            visibility: TargetVisibilityV1::Public,
            ownership: Vec::new(),
            return_ownership: ReturnOwnership::Owned,
        },
        span: ByteRange {
            start,
            end: out.position(),
        },
        witnesses,
        construction: None,
        context: KotlinContextV1::Store,
        result: KotlinResultV1::Call,
    });
    Ok(())
}
