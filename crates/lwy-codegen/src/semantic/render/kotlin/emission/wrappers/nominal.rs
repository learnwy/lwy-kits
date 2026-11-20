//! Actual private wrappers and typed staged operations; factory setup owns their real tokens.
use crate::semantic::render::kotlin::{
    emission_ir::*,
    shape,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};
mod layout;
mod types;
mod frames;
mod operations;
mod protocols;
mod owners;
use layout::Layout;

pub(in crate::semantic::render::kotlin::emission) struct Emission {
    pub bytes: Vec<u8>,
    pub operations: Vec<TypeOperationV1>,
    pub symbols: Vec<TypeSymbol>,
    pub declarations: Vec<Declaration>,
    pub owner: OwnerDeclaration,
}

pub(in crate::semantic::render::kotlin::emission) fn supports(shape: &TypeShape) -> bool {
    matches!(
        shape,
        TypeShape::Record { .. }
            | TypeShape::Enum { .. }
            | TypeShape::Union { .. }
            | TypeShape::Newtype { .. }
            | TypeShape::Tuple(_)
    )
}

pub(in crate::semantic::render::kotlin::emission) fn generate(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    plan: &TargetPackagePlanV1,
    path: &str,
    unit: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Emission, E> {
    let layout = Layout::new(node)?;
    let mut facts = None;
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push(
            "\n\nimport learnwy.app.values.*\nimport learnwy.app.values.execution.*\n\n",
            k,
        )?;
        let owner = types::declarations(out, &layout, &request.graph.nodes, k)?;
        let mut constructors = Vec::new();
        k.admit_items(layout.cases() as u64)?;
        constructors
            .try_reserve_exact(layout.cases())
            .map_err(|_| E::Limit)?;
        for case in 0..layout.cases() {
            k.unit()?;
            constructors.push(frames::source(out, &layout, &request.graph.nodes, case, k)?);
        }
        let operations = operations::source(out, &layout, &request.graph.nodes, unit, k)?;
        facts = Some((owner, constructors, operations));
        Ok(())
    })?;
    let content = k.digest(&bytes).map_err(|_| E::Limit)?;
    let (owner_span, constructors, operations) = facts.ok_or(E::ProjectionMismatch)?;
    let owner = owners::record(
        &layout,
        &request.graph.nodes,
        k.copy(&owner_span)?,
        path,
        plan,
        &content,
        k,
    )?;
    let mut result = Emission {
        bytes,
        operations: Vec::new(),
        symbols: Vec::new(),
        declarations: Vec::new(),
        owner,
    };
    symbol(
        &mut result,
        node.id,
        SymbolRole::Type,
        target(node.id, "", None, path, plan, k)?,
        k,
    )?;
    for record in operations {
        k.unit()?;
        let target = target(node.id, &record.suffix, None, path, plan, k)?;
        let role = match record.role {
            ValueOperationRoleV1::Clone => Some(SymbolRole::Clone),
            ValueOperationRoleV1::Release => Some(SymbolRole::Release),
            _ => None,
        };
        if let Some(role) = role {
            symbol(&mut result, node.id, role, k.copy(&target)?, k)?;
        }
        let signature = ConcreteTargetSignatureV1 {
            context: record.context,
            parameters: record.parameters,
            returns: TargetTypeRefV1::Graph(record.result),
            return_ownership: record.ownership,
            convention: TargetConventionV1::Leaf,
        };
        operation(
            &mut result,
            NominalOperation {
                id: node.id,
                role: record.role,
                member: record.member,
                target,
                signature,
                visibility: record.visibility,
                span: record.span,
                context: if record.context == TargetContextV1::Call {
                    KotlinContextV1::Store
                } else {
                    KotlinContextV1::None
                },
                result: record.result_kind,
                construction: None,
            },
            &content,
            k,
        )?;
    }
    for frame in constructors {
        k.unit()?;
        let class = text::string(k, |out, k| frames::frame_name(out, node.id, frame.case, k))?;
        let owner = target(node.id, "Owner", None, path, plan, k)?;
        let begin = target(node.id, "begin", Some(&class), path, plan, k)?;
        let abort = target(node.id, "close", Some(&class), path, plan, k)?;
        let finish = target(node.id, "finish", Some(&class), path, plan, k)?;
        let mut parameters = Vec::new();
        let mut stages = Vec::new();
        k.admit_items(frame.stages.len() as u64 * 2)?;
        parameters
            .try_reserve_exact(frame.stages.len())
            .map_err(|_| E::Limit)?;
        stages
            .try_reserve_exact(frame.stages.len())
            .map_err(|_| E::Limit)?;
        for (index, (parameter, span)) in frame.stages.into_iter().enumerate() {
            k.unit()?;
            let method = text::string(k, |out, k| {
                out.push("stage", k)?;
                out.unsigned(index as u64, k)
            })?;
            parameters.push(k.copy(&parameter)?);
            stages.push(KotlinConstructionStageV1 {
                parameter,
                target: target(node.id, &method, Some(&class), path, plan, k)?,
                span,
            });
        }
        let member = layout
            .case_name(frame.case)
            .map(|name| text::string(k, |out, k| out.push(name, k)))
            .transpose()?;
        let role = if layout.sum() {
            ValueOperationRoleV1::CaseMake
        } else {
            ValueOperationRoleV1::Make
        };
        if !layout.sum() {
            symbol(
                &mut result,
                node.id,
                SymbolRole::Constructor,
                k.copy(&finish)?,
                k,
            )?;
        }
        let construction = KotlinConstructionV1 {
            input: crate::semantic::render::kotlin::emission_ir::KotlinConstructionInputV1::Owner,
            owner,
            owner_span: k.copy(&owner_span)?,
            begin,
            begin_span: frame.begin,
            stages,
            abort,
            abort_span: frame.close,
        };
        let signature = ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters,
            returns: TargetTypeRefV1::Graph(node.id),
            return_ownership: ReturnOwnership::Owned,
            convention: TargetConventionV1::Leaf,
        };
        operation(
            &mut result,
            NominalOperation {
                id: node.id,
                role,
                member,
                target: finish,
                signature,
                visibility: operations::target_visibility(layout.case_visibility(frame.case, k)?),
                span: frame.finish,
                context: KotlinContextV1::Store,
                result: KotlinResultV1::Call,
                construction: Some(construction),
            },
            &content,
            k,
        )?;
    }
    Ok(result)
}

struct NominalOperation {
    id: TypeId,
    role: ValueOperationRoleV1,
    member: Option<String>,
    target: EmittedSymbol,
    signature: ConcreteTargetSignatureV1,
    visibility: TargetVisibilityV1,
    span: ByteRange,
    context: KotlinContextV1,
    result: KotlinResultV1,
    construction: Option<KotlinConstructionV1>,
}
fn operation(
    output: &mut Emission,
    input: NominalOperation,
    content: &Digest,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let NominalOperation {
        id,
        role,
        member,
        target,
        signature,
        visibility,
        span,
        context,
        result,
        construction,
    } = input;
    k.admit_items(signature.parameters.len() as u64 + 2)?;
    let mut ownership = Vec::new();
    ownership
        .try_reserve_exact(signature.parameters.len())
        .map_err(|_| E::Limit)?;
    for parameter in &signature.parameters {
        k.unit()?;
        ownership.push(parameter.ownership);
    }
    let operation = TypeOperationV1 {
        type_id: id,
        role,
        member,
        target,
        return_ownership: signature.return_ownership,
        signature,
        visibility,
        ownership,
    };
    output.operations.try_reserve(1).map_err(|_| E::Limit)?;
    output.declarations.try_reserve(1).map_err(|_| E::Limit)?;
    output.declarations.push(Declaration {
        operation: k.copy(&operation)?,
        span,
        context,
        result,
        artifact: k.copy(content)?,
        construction,
        invocation: None,
        witnesses: Vec::new(),
    });
    output.operations.push(operation);
    Ok(())
}
fn symbol(
    output: &mut Emission,
    id: TypeId,
    role: SymbolRole,
    target: EmittedSymbol,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.admit_items(1)?;
    output.symbols.try_reserve(1).map_err(|_| E::Limit)?;
    output.symbols.push(TypeSymbol {
        key: SymbolKey {
            ty: id,
            role,
            member: None,
        },
        target,
    });
    Ok(())
}
fn target(
    id: TypeId,
    suffix: &str,
    class: Option<&str>,
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    k.admit_items(if class.is_some() { 2 } else { 1 })?;
    let mut module = Vec::new();
    module
        .try_reserve_exact(if class.is_some() { 2 } else { 1 })
        .map_err(|_| E::Limit)?;
    module.push(k.copy(&plan.package.public_entry)?);
    if let Some(class) = class {
        k.ident(class)?;
        if class.len() > plan.symbol_limit as usize {
            return Err(E::SymbolMismatch);
        }
        module.push(text::string(k, |out, k| out.push(class, k))?);
    }
    let name = text::string(k, |out, k| {
        if class.is_some() {
            out.push(suffix, k)
        } else {
            name(out, id, suffix, k)
        }
    })?;
    k.ident(&name)?;
    if name.len() > plan.symbol_limit as usize {
        return Err(E::SymbolMismatch);
    }
    Ok(EmittedSymbol {
        module,
        name,
        artifact: text::string(k, |out, k| out.push(path, k))?,
    })
}
fn name(out: &mut Text, id: TypeId, suffix: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    shape::ty(out, id, k)?;
    out.push(suffix, k)
}
fn field_name(out: &mut Text, case: usize, field: usize, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("f", k)?;
    out.unsigned(case as u64, k)?;
    out.push("_", k)?;
    out.unsigned(field as u64, k)
}
fn stored(node: &TypeNode) -> bool {
    match node.shape {
        TypeShape::Scalar(kind) => shape::scalar(kind).is_some_and(|s| s.owned),
        TypeShape::RuntimeToken { .. } => false,
        _ => true,
    }
}
