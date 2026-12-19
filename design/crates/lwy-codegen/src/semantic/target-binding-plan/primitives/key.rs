//! One canonical concrete-key normalization and encoding implementation.
use super::super::{owner::Owned, *};
use crate::semantic::{
    graph::DeclarationKind,
    render_control::*,
    request::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
};
use TargetBindingReadErrorV1 as E;
enum Task<'a> {
    Signature(&'a mut DeclSignature),
    Type(&'a mut DeclType),
    Argument(&'a mut DeclArgument),
}
fn effect_order(
    a: &OperationRef,
    b: &OperationRef,
    k: &mut Kernel<'_, '_>,
) -> Result<std::cmp::Ordering, E> {
    let first = k
        .compare_bytes(a.interface_id.as_bytes(), b.interface_id.as_bytes())
        .map_err(|_| R::Limit)?;
    if !first.is_eq() {
        return Ok(first);
    }
    k.unit()?;
    let version = a.version.cmp(&b.version);
    if !version.is_eq() {
        return Ok(version);
    }
    Ok(
        k.compare_bytes(a.operation.as_bytes(), b.operation.as_bytes())
            .map_err(|_| R::Limit)?,
    )
}
fn normalize_signature(signature: &mut DeclSignature, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if !signature.type_parameters.is_empty()
        || !signature.const_parameters.is_empty()
        || !signature.codec_profile_parameters.is_empty()
    {
        return Err(E::SignatureMismatch);
    }
    for (index, parameter) in signature.parameters.iter_mut().enumerate() {
        k.unit()?;
        let name = format!("p{index}");
        for _ in name.bytes() {
            k.unit()?;
        }
        parameter.name = name;
    }
    for effect in &signature.effects {
        k.unit()?;
        if effect.interface_id.is_empty() || effect.operation.is_empty() || effect.version == 0 {
            return Err(E::SignatureMismatch);
        }
    }
    for index in 1..signature.effects.len() {
        let mut at = index;
        while at > 0 {
            if !effect_order(&signature.effects[at - 1], &signature.effects[at], k)?.is_gt() {
                break;
            }
            k.unit()?;
            signature.effects.swap(at - 1, at);
            at -= 1;
        }
    }
    let mut at = 1;
    while at < signature.effects.len() {
        if effect_order(&signature.effects[at - 1], &signature.effects[at], k)?.is_eq() {
            // Shift explicitly so actual movement remains bounded and charged.
            for index in at..signature.effects.len() - 1 {
                k.unit()?;
                signature.effects.swap(index, index + 1);
            }
            signature.effects.pop();
        } else {
            at += 1;
        }
    }
    Ok(())
}
fn normalize_tasks(mut tasks: Stack<Task<'_>>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    while let Some(task) = tasks.pop() {
        k.unit()?;
        match task {
            Task::Signature(signature) => {
                normalize_signature(signature, k)?;
                tasks.push(Task::Type(&mut signature.returns));
                for parameter in &mut signature.parameters {
                    k.unit()?;
                    tasks.push(Task::Type(&mut parameter.ty));
                }
            }
            Task::Argument(argument) => match argument {
                DeclArgument::Type(ty) => tasks.push(Task::Type(ty)),
                DeclArgument::Length(_) | DeclArgument::CodecProfile(_) => {}
                _ => return Err(E::SignatureMismatch),
            },
            Task::Type(ty) => match ty {
                DeclType::Named { symbol, args } => {
                    if symbol.kind == DeclarationKind::Alias {
                        return Err(E::SignatureMismatch);
                    }
                    for argument in args {
                        k.unit()?;
                        tasks.push(Task::Argument(argument));
                    }
                }
                DeclType::Tuple(values) => {
                    for value in values {
                        k.unit()?;
                        tasks.push(Task::Type(value));
                    }
                }
                DeclType::Callable(signature) => tasks.push(Task::Signature(signature)),
                _ => return Err(E::SignatureMismatch),
            },
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn normalized_signature(
    value: &DeclSignature,
    k: &mut Kernel<'_, '_>,
) -> Result<Owned<DeclSignature>, E> {
    let mut owner = Owned::copy(value, k)?;
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(owner.get_mut()));
    normalize_tasks(tasks, k)?;
    Ok(owner)
}
pub(in crate::semantic::target_binding_plan) fn canonical(
    value: &ConcreteBindingKeyV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Owned<ConcreteBindingKeyV1>, E> {
    let mut owner = Owned::copy(value, k)?;
    let key = owner.get_mut();
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(&mut key.signature));
    for argument in &mut key.arguments {
        k.unit()?;
        tasks.push(Task::Argument(argument));
    }
    normalize_tasks(tasks, k)?;
    match (&key.operation, &key.finite_call) {
        (
            OperationIdentityV1::Declaration(_),
            FiniteCallV1::Ordinary | FiniteCallV1::SlotRequest(_) | FiniteCallV1::SlotCancel(_),
        ) => {}
        (OperationIdentityV1::SyntaxFinite { rule, .. }, call)
            if matches!(
                (rule, call),
                (SyntaxRuleV1::FormatInterpolate, FiniteCallV1::Format(_))
                    | (SyntaxRuleV1::ArrayConstruct, FiniteCallV1::ArrayConstruct)
                    | (SyntaxRuleV1::TupleConstruct, FiniteCallV1::TupleConstruct)
                    | (SyntaxRuleV1::TupleProject, FiniteCallV1::TupleProject(_))
            ) => {}
        _ => return Err(E::IdentityMismatch),
    }
    Ok(owner)
}
/// Encode the full concrete key under the original request/control work owner.
/// This performs neutral normalization only; checked alias/bound/effect facts stay with FRONT.
pub fn encode_concrete_binding_key_with_work_v1(
    request: &TypeEmissionRequest,
    key: &ConcreteBindingKeyV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| {
            let key = canonical(key, k)?;
            Ok(k.key(key.get())?)
        },
        super::error::rejected,
    )
}
