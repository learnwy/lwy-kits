//! Concrete ordinary callable storage and a typed physical argument product.
use super::source;
use crate::semantic::render::kotlin::emission_ir::{
    CallableDeclaration, Declaration, KotlinCallableArgumentV1, KotlinCallableOwnerV1,
    KotlinContextV1, KotlinResultV1,
};
use crate::semantic::render::kotlin::{shape, text};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::kotlin::emission) fn supports(node: &TypeNode) -> bool {
    matches!(&node.shape,TypeShape::Callable(signature) if signature.mode==CallMode::Sync && signature.effects.is_empty())
}
pub(in crate::semantic::render::kotlin::emission) fn generate(
    node: &TypeNode,
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<u8>, source::Spans, CallableDeclaration, Declaration), E> {
    let TypeShape::Callable(signature) = &node.shape else {
        return Err(E::ProjectionMismatch);
    };
    let mut spans: source::Spans = Default::default();
    let mut owner_span = None;
    let mut invocation_span = None;
    let mut preparation_span = None;
    let mut retirement_span = None;
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push(
            "\n\nimport learnwy.app.values.*\nimport learnwy.app.values.execution.*\n\n",
            k,
        )?;
        let start = out.position();
        out.push("public class ", k)?;
        name(out, node.id, "ArgumentsTag", k)?;
        out.push(" private constructor()\npublic typealias ", k)?;
        shape::ty(out, node.id, k)?;
        out.push(" = learnwy.app.runtime.LCallable<LTuple<", k)?;
        name(out, node.id, "ArgumentsTag", k)?;
        out.push(">, ", k)?;
        shape::ty(out, signature.returns, k)?;
        out.push(">\n", k)?;
        spans[0] = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public class ", k)?;
        name(out, node.id, "ArgumentsOwner", k)?;
        out.push(" private constructor(@get:kotlin.jvm.JvmSynthetic internal val definition: TupleDefinition<",k)?;
        name(out, node.id, "ArgumentsTag", k)?;
        out.push(">) {\n", k)?;
        for (index, parameter) in signature.parameters.iter().enumerate() {
            k.unit()?;
            out.push("    @get:kotlin.jvm.JvmSynthetic @set:kotlin.jvm.JvmSynthetic internal lateinit var p",k)?;
            out.unsigned(index as u64, k)?;
            out.push(": TupleMember<", k)?;
            name(out, node.id, "ArgumentsTag", k)?;
            out.push(", ", k)?;
            shape::ty(out, parameter.ty, k)?;
            out.push(">\n", k)?;
        }
        out.push("    internal companion object {\n        @kotlin.jvm.JvmSynthetic internal fun issue(definition: TupleDefinition<",k)?;
        name(out, node.id, "ArgumentsTag", k)?;
        out.push(">): ", k)?;
        name(out, node.id, "ArgumentsOwner", k)?;
        out.push(" = ", k)?;
        name(out, node.id, "ArgumentsOwner", k)?;
        out.push("(definition)\n    }\n}\n", k)?;
        owner_span = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public fun ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("_clone(value: ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("): Call<", k)?;
        shape::ty(out, node.id, k)?;
        out.push("> = value.clone()\n", k)?;
        spans[1] = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public fun ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("_release(value: ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("): Verdict<LUnit, Misuse> = when (val result = value.release()) {\n    is Verdict.Err -> result\n    is Verdict.Ok -> Verdict.Ok(LUnit)\n}\n",k)?;
        spans[2] = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public fun ", k)?;
        name(out, node.id, "_prepare", k)?;
        out.push("(value: ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("): Call<", k)?;
        prepared(out, node.id, signature.returns, k)?;
        out.push("> = value.prepare()\n", k)?;
        let span = ByteRange {
            start,
            end: out.position(),
        };
        spans[3] = Some(k.copy(&span)?);
        preparation_span = Some(span);
        let start = out.position();
        out.push("public fun ", k)?;
        name(out, node.id, "_retireInvocation", k)?;
        out.push("(value: ", k)?;
        prepared(out, node.id, signature.returns, k)?;
        out.push("): Verdict<Unit, Misuse> = value.close()\n", k)?;
        let span = ByteRange {
            start,
            end: out.position(),
        };
        spans[4] = Some(k.copy(&span)?);
        retirement_span = Some(span);
        let start = out.position();
        out.push("public fun ", k)?;
        name(out, node.id, "_invoke", k)?;
        out.push("(value: ", k)?;
        prepared(out, node.id, signature.returns, k)?;
        out.push(", arguments: LTuple<", k)?;
        name(out, node.id, "ArgumentsTag", k)?;
        out.push(">): Call<", k)?;
        shape::ty(out, signature.returns, k)?;
        out.push("> = value.invoke(arguments)\n", k)?;
        let span = ByteRange {
            start,
            end: out.position(),
        };
        spans[6] = Some(k.copy(&span)?);
        invocation_span = Some(span);
        Ok(())
    })?;
    let mut arguments = Vec::new();
    k.admit_items(signature.parameters.len() as u64)?;
    arguments
        .try_reserve_exact(signature.parameters.len())
        .map_err(|_| E::Limit)?;
    for (index, parameter) in signature.parameters.iter().enumerate() {
        k.unit()?;
        let member = text::string(k, |out, k| {
            out.push("p", k)?;
            out.unsigned(index as u64, k)
        })?;
        arguments.push(KotlinCallableArgumentV1 {
            parameter: TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(parameter.ty),
                ownership: parameter.ownership,
            },
            target: target(node.id, Some(&member), path, plan, k)?,
        });
    }
    let owner = KotlinCallableOwnerV1 {
        ty: node.id,
        value: target(node.id, None, path, plan, k)?,
        marker: renamed(node.id, "ArgumentsTag", path, plan, k)?,
        owner: renamed(node.id, "ArgumentsOwner", path, plan, k)?,
        span: owner_span.ok_or(E::ProjectionMismatch)?,
        create: target(node.id, Some("issue"), path, plan, k)?,
        definition: target(node.id, Some("definition"), path, plan, k)?,
        arguments,
        returns: signature.returns,
        prepare: renamed(node.id, "_prepare", path, plan, k)?,
        prepare_span: preparation_span.ok_or(E::ProjectionMismatch)?,
        retire: renamed(node.id, "_retireInvocation", path, plan, k)?,
        retire_span: retirement_span.ok_or(E::ProjectionMismatch)?,
    };
    let content = k.digest(&bytes)?;
    let declaration = CallableDeclaration {
        owner,
        artifact: k.copy(&content)?,
    };
    let mut parameters = Vec::new();
    let mut ownership = Vec::new();
    let count = signature.parameters.len().checked_add(1).ok_or(E::Limit)?;
    k.admit_items((count as u64).checked_mul(2).ok_or(E::Limit)?)?;
    parameters.try_reserve_exact(count).map_err(|_| E::Limit)?;
    ownership.try_reserve_exact(count).map_err(|_| E::Limit)?;
    parameters.push(TargetParameterV1 {
        r#type: TargetTypeRefV1::Graph(node.id),
        ownership: Ownership::Borrow,
    });
    ownership.push(Ownership::Borrow);
    for parameter in &signature.parameters {
        k.unit()?;
        parameters.push(TargetParameterV1 {
            r#type: TargetTypeRefV1::Graph(parameter.ty),
            ownership: parameter.ownership,
        });
        ownership.push(parameter.ownership);
    }
    let operation = TypeOperationV1 {
        type_id: node.id,
        role: ValueOperationRoleV1::CallableEntry,
        member: None,
        target: renamed(node.id, "_invoke", path, plan, k)?,
        signature: ConcreteTargetSignatureV1 {
            context: TargetContextV1::None,
            parameters,
            returns: TargetTypeRefV1::Graph(signature.returns),
            return_ownership: signature.return_ownership,
            convention: TargetConventionV1::Leaf,
        },
        visibility: TargetVisibilityV1::Public,
        ownership,
        return_ownership: signature.return_ownership,
    };
    let invocation = Declaration {
        operation,
        span: invocation_span.ok_or(E::ProjectionMismatch)?,
        context: KotlinContextV1::None,
        result: KotlinResultV1::Call,
        artifact: content,
        construction: None,
        invocation: Some(node.id),
        witnesses: Vec::new(),
    };
    Ok((bytes, spans, declaration, invocation))
}
fn target(
    id: TypeId,
    member: Option<&str>,
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    let mut target = renamed(id, "", path, plan, k)?;
    if let Some(member) = member {
        k.admit_items(1)?;
        target.module.try_reserve(1).map_err(|_| E::Limit)?;
        target.module.push(text::string(k, |out, k| {
            name(out, id, "ArgumentsOwner", k)
        })?);
        k.ident(member)?;
        if member.len() > plan.symbol_limit as usize {
            return Err(E::SymbolMismatch);
        }
        target.name = text::string(k, |out, k| out.push(member, k))?;
    }
    Ok(target)
}
fn renamed(
    id: TypeId,
    suffix: &str,
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    let name = text::string(k, |out, k| name(out, id, suffix, k))?;
    k.ident(&name)?;
    if name.len() > plan.symbol_limit as usize {
        return Err(E::SymbolMismatch);
    }
    let mut module = Vec::new();
    k.admit_items(1)?;
    module.try_reserve_exact(1).map_err(|_| E::Limit)?;
    module.push(k.copy(&plan.package.public_entry)?);
    Ok(EmittedSymbol {
        module,
        name,
        artifact: text::string(k, |out, k| out.push(path, k))?,
    })
}
fn name(out: &mut text::Text, id: TypeId, suffix: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    shape::ty(out, id, k)?;
    out.push(suffix, k)
}

fn prepared(
    out: &mut text::Text,
    id: TypeId,
    returns: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("learnwy.app.runtime.PreparedCallable<LTuple<", k)?;
    name(out, id, "ArgumentsTag", k)?;
    out.push(">, ", k)?;
    shape::ty(out, returns, k)?;
    out.push(">", k)
}
