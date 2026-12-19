//! Fixed-array Make is an actual staged sequence declaration, without a flat JVM arity cap.
use crate::semantic::render::kotlin::emission_ir::{
    DeclarationDraft, KotlinConstructionInputV1, KotlinConstructionStageV1, KotlinConstructionV1,
    KotlinContextV1, KotlinResultV1,
};
use crate::semantic::render::kotlin::{
    shape,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::ByteRange,
    symbol::EmittedSymbol,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

fn target(
    id: TypeId,
    method: &str,
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    let mut result = crate::semantic::render::kotlin::emission::ranges::index::target(
        id, method, path, None, plan, k,
    )?;
    let class = text::string(k, |out, k| {
        shape::ty(out, id, k)?;
        out.push("Construction", k)
    })?;
    k.admit_items(1)?;
    result.module.try_reserve(1).map_err(|_| E::Limit)?;
    if class.len() > plan.symbol_limit as usize {
        return Err(E::SymbolMismatch);
    }
    k.ident(&class)?;
    result.module.push(class);
    result.name = text::string(k, |out, k| out.push(method, k))?;
    k.ident(&result.name)?;
    Ok(result)
}
pub(in crate::semantic::render::kotlin::emission) fn source(
    out: &mut Text,
    node: &TypeNode,
    nodes: &[TypeNode],
    path: &str,
    plan: &TargetPackagePlanV1,
    records: &mut Vec<DeclarationDraft>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let TypeShape::Array { element, length } = node.shape else {
        return Ok(());
    };
    let parameter = TargetParameterV1 {
        r#type: TargetTypeRefV1::Graph(element),
        ownership: if shape::owned(&shape::find(nodes, element, k)?.shape) {
            Ownership::Borrow
        } else {
            Ownership::Value
        },
    };
    let start = out.position();
    out.push("public class ", k)?;
    shape::ty(out, node.id, k)?;
    out.push("Construction private constructor(private val original: ValueStore, private val element: ValueWitness<", k)?;
    shape::ty(out, element, k)?;
    out.push(">, private val construction: SequenceConstruction<", k)?;
    shape::ty(out, element, k)?;
    out.push(">) {\n    private var next = 0uL\n", k)?;
    let mut stages = Vec::new();
    let mut parameters = Vec::new();
    let mut ownership = Vec::new();
    // Each emitted slot is charged before it is allocated; target resource limits,
    // rather than a language-family cap or a narrowed length, bound this source.
    for index in 0..length {
        k.unit()?;
        k.admit_items(3)?;
        stages.try_reserve(1).map_err(|_| E::Limit)?;
        parameters.try_reserve(1).map_err(|_| E::Limit)?;
        ownership.try_reserve(1).map_err(|_| E::Limit)?;
        let method = text::string(k, |out, k| {
            out.push("stage", k)?;
            out.unsigned(index, k)
        })?;
        let begin = out.position();
        out.push("    public fun ", k)?;
        out.push(&method, k)?;
        out.push("(value: ", k)?;
        shape::ty(out, element, k)?;
        out.push("): Call<LUnit> {\n        if (next != ", k)?;
        out.unsigned(index, k)?;
        out.push("uL) return original.work.failCall(FaultClass.INVALID_FOREIGN_VALUE)\n        return when (val staged = construction.push(value)) {\n            is Call.Halted -> staged\n            is Call.Completed -> { next += 1uL; staged }\n        }\n    }\n", k)?;
        stages.push(KotlinConstructionStageV1 {
            parameter: k.copy(&parameter)?,
            target: target(node.id, &method, path, plan, k)?,
            span: ByteRange {
                start: begin,
                end: out.position(),
            },
        });
        parameters.push(k.copy(&parameter)?);
        ownership.push(parameter.ownership);
    }
    let finish_start = out.position();
    out.push("    public fun finish(store: ValueStore): Call<", k)?;
    shape::ty(out, node.id, k)?;
    out.push("> {\n        if (store !== original) return store.work.failCall(FaultClass.INVALID_FOREIGN_VALUE)\n        return try { when (val finished = construction.finishArray()) {\n            is Call.Halted -> finished\n            is Call.Completed -> try { ", k)?;
    shape::ty(out, node.id, k)?;
    out.push(
        ".witness(element).importValue(store, ValueWitness.array(element, ",
        k,
    )?;
    out.unsigned(length, k)?;
    out.push("uL), finished.value) } finally { finished.value.release() }\n        } } finally { close() }\n    }\n", k)?;
    let finish = ByteRange {
        start: finish_start,
        end: out.position(),
    };
    let close_start = out.position();
    out.push(
        "    public fun close(): Verdict<Unit, Misuse> = construction.close()\n",
        k,
    )?;
    let close = ByteRange {
        start: close_start,
        end: out.position(),
    };
    out.push("    public companion object {\n", k)?;
    let begin_start = out.position();
    out.push(
        "        public fun begin(store: ValueStore, element: ValueWitness<",
        k,
    )?;
    shape::ty(out, element, k)?;
    out.push(">): Call<", k)?;
    shape::ty(out, node.id, k)?;
    out.push(
        "Construction> = when (val opened = SequenceConstruction.begin(store, element, ",
        k,
    )?;
    out.unsigned(length, k)?;
    out.push("uL)) {\n            is Call.Halted -> opened\n            is Call.Completed -> try { Call.Completed(", k)?;
    shape::ty(out, node.id, k)?;
    out.push("Construction(store, element, opened.value)) } catch (_: OutOfMemoryError) {\n                opened.value.close()\n                store.work.failCall(FaultClass.ALLOCATION_FAILED)\n            }\n        }\n", k)?;
    let begin = ByteRange {
        start: begin_start,
        end: out.position(),
    };
    out.push("    }\n}\n", k)?;
    let owner = crate::semantic::render::kotlin::emission::ranges::index::target(
        node.id,
        "Construction",
        path,
        None,
        plan,
        k,
    )?;
    k.admit_items(1)?;
    records.try_reserve(1).map_err(|_| E::Limit)?;
    records.push(DeclarationDraft {
        operation: TypeOperationV1 {
            type_id: node.id,
            role: ValueOperationRoleV1::Make,
            member: None,
            target: target(node.id, "finish", path, plan, k)?,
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
        span: finish,
        witnesses: Vec::new(),
        context: KotlinContextV1::Store,
        result: KotlinResultV1::Call,
        construction: Some(KotlinConstructionV1 {
            input: KotlinConstructionInputV1::StoreWitness(element),
            owner,
            owner_span: ByteRange {
                start,
                end: out.position(),
            },
            begin: target(node.id, "begin", path, plan, k)?,
            begin_span: begin,
            abort: target(node.id, "close", path, plan, k)?,
            abort_span: close,
            stages,
        }),
    });
    Ok(())
}
