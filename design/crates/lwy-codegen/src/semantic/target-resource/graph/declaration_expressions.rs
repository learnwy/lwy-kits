//! Iterative local-binder validation for callable metadata and type/trait bounds.
use super::super::{kernel::Kernel, wire::codec::wire_stack::Stack, *};
use crate::semantic::{graph::*, request::*};
use TargetResourceReadErrorV1 as E;
#[derive(Clone, Copy)]
struct Counts {
    types: usize,
    consts: usize,
    profiles: usize,
    self_type: bool,
}

use super::declarations::DeclarationLookup;
#[derive(Clone, Copy)]
enum SignatureScope {
    Local { self_type: bool },
    Enclosing(Counts),
}
#[derive(Clone, Copy)]
enum NestedScope {
    LocalSignature,
    EnclosingDeclaration,
}
enum Task<'a> {
    Signature(&'a DeclSignature, SignatureScope),
    Type(&'a DeclType, Counts),
    Bound(&'a BoundDecl, Counts),
}
fn names(
    types: &[TypeParameterDecl],
    consts: &[ConstParameterDecl],
    profiles: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let capacity = types
        .len()
        .checked_add(consts.len())
        .and_then(|count| count.checked_add(profiles.len()))
        .ok_or(E::Limit)?;
    k.work.admit_items(capacity as u64).map_err(|_| E::Limit)?;
    let mut all = Vec::new();
    all.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    for parameter in types {
        k.unit()?;
        all.push(&parameter.name);
    }
    for parameter in consts {
        k.unit()?;
        all.push(&parameter.name);
    }
    for profile in profiles {
        k.unit()?;
        all.push(profile);
    }
    k.order(&all, |name| *name)?;
    for name in all {
        k.ident(name)?;
    }
    Ok(())
}
fn run(
    mut tasks: Stack<Task<'_>>,
    declarations: Option<DeclarationLookup<'_>>,
    nested_scope: NestedScope,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    while let Some(task) = tasks.pop() {
        k.unit()?;
        match task {
            Task::Signature(signature, scope) => {
                names(
                    &signature.type_parameters,
                    &signature.const_parameters,
                    &signature.codec_profile_parameters,
                    k,
                )?;
                k.order(&signature.parameters, |parameter| &parameter.name)?;
                k.order(&signature.effects, |operation| operation)?;
                let counts = match scope {
                    SignatureScope::Local { self_type } => Counts {
                        types: signature.type_parameters.len(),
                        consts: signature.const_parameters.len(),
                        profiles: signature.codec_profile_parameters.len(),
                        self_type,
                    },
                    SignatureScope::Enclosing(counts) => {
                        // A source Fn type refers to the enclosing declaration's
                        // formals. Binding instantiation substitutes those same
                        // positions and forbids new nested generic binders.
                        if !signature.type_parameters.is_empty()
                            || !signature.const_parameters.is_empty()
                            || !signature.codec_profile_parameters.is_empty()
                        {
                            return Err(E::GraphInvalid);
                        }
                        counts
                    }
                };
                tasks.push(Task::Type(&signature.returns, counts));
                for parameter in &signature.parameters {
                    k.ident(&parameter.name)?;
                    tasks.push(Task::Type(&parameter.ty, counts));
                }
                for parameter in &signature.type_parameters {
                    for bound in &parameter.bounds {
                        k.unit()?;
                        tasks.push(Task::Bound(bound, counts));
                    }
                }
            }
            Task::Bound(bound, counts) => {
                if bound.trait_symbol.kind != DeclarationKind::Trait {
                    return Err(E::GraphInvalid);
                }
                if let Some(declarations) = declarations {
                    let DeclarationBodyV1::Type {
                        type_parameters,
                        const_parameters,
                        codec_profile_parameters,
                    } = &declarations.find(&bound.trait_symbol, k)?.body
                    else {
                        return Err(E::GraphInvalid);
                    };
                    if !const_parameters.is_empty()
                        || !codec_profile_parameters.is_empty()
                        || type_parameters.len() != bound.arguments.len()
                    {
                        return Err(E::GraphInvalid);
                    }
                }
                for argument in &bound.arguments {
                    k.unit()?;
                    tasks.push(Task::Type(argument, counts));
                }
            }
            Task::Type(ty, counts) => match ty {
                DeclType::Parameter(index) => {
                    if *index as usize >= counts.types {
                        return Err(E::GraphInvalid);
                    }
                }
                DeclType::SelfType => {
                    if !counts.self_type {
                        return Err(E::GraphInvalid);
                    }
                }
                DeclType::Tuple(elements) => {
                    for element in elements {
                        k.unit()?;
                        tasks.push(Task::Type(element, counts));
                    }
                }
                DeclType::Callable(signature) => {
                    let scope = match nested_scope {
                        NestedScope::LocalSignature => SignatureScope::Local {
                            self_type: counts.self_type,
                        },
                        NestedScope::EnclosingDeclaration => SignatureScope::Enclosing(counts),
                    };
                    tasks.push(Task::Signature(signature, scope));
                }
                DeclType::Named { symbol, args } => {
                    let arity = if let Some(declarations) = declarations {
                        let DeclarationBodyV1::Type {
                            type_parameters,
                            const_parameters,
                            codec_profile_parameters,
                        } = &declarations.find(symbol, k)?.body
                        else {
                            return Err(E::GraphInvalid);
                        };
                        let types = type_parameters.len();
                        let consts = const_parameters.len();
                        let profiles = codec_profile_parameters.len();
                        if args.len()
                            != types
                                .checked_add(consts)
                                .and_then(|n| n.checked_add(profiles))
                                .ok_or(E::Limit)?
                        {
                            return Err(E::GraphInvalid);
                        }
                        Some((types, consts))
                    } else {
                        // Ordinary structural signatures have explicit syntax, not an
                        // externally supplied declaration body/arity table.
                        None
                    };
                    for (index, argument) in args.iter().enumerate() {
                        k.unit()?;
                        match argument {
                            DeclArgument::Type(ty)
                                if arity.is_none_or(|(types, _)| index < types) =>
                            {
                                tasks.push(Task::Type(ty, counts))
                            }
                            DeclArgument::Length(_)
                                if arity.is_none_or(|(types, consts)| {
                                    index >= types && index < types + consts
                                }) => {}
                            DeclArgument::LengthParameter(parameter)
                                if arity.is_none_or(|(types, consts)| {
                                    index >= types && index < types + consts
                                }) && (*parameter as usize) < counts.consts => {}
                            DeclArgument::CodecProfile(_)
                                if arity.is_none_or(|(types, consts)| index >= types + consts) => {}
                            DeclArgument::CodecProfileParameter(parameter)
                                if arity.is_none_or(|(types, consts)| index >= types + consts)
                                    && (*parameter as usize) < counts.profiles => {}
                            _ => return Err(E::GraphInvalid),
                        }
                    }
                }
            },
        }
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn helper_signature_canonical(
    signature: &DeclSignature,
    declarations: super::declarations::CanonicalDeclarations<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(
        signature,
        SignatureScope::Local { self_type: false },
    ));
    run(
        tasks,
        Some(DeclarationLookup::Canonical(declarations)),
        NestedScope::LocalSignature,
        k,
    )
}
pub(in crate::semantic::target_resource) fn declaration_signature(
    signature: &DeclSignature,
    declarations: super::declarations::CanonicalDeclarations<'_>,
    self_type: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(
        signature,
        SignatureScope::Local { self_type },
    ));
    run(
        tasks,
        Some(DeclarationLookup::Canonical(declarations)),
        NestedScope::EnclosingDeclaration,
        k,
    )
}
pub(in crate::semantic::target_resource) fn bounds(
    types: &[TypeParameterDecl],
    consts: &[ConstParameterDecl],
    profiles: &[String],
    self_type: bool,
    declarations: super::declarations::CanonicalDeclarations<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    names(types, consts, profiles, k)?;
    let counts = Counts {
        types: types.len(),
        consts: consts.len(),
        profiles: profiles.len(),
        self_type,
    };
    let mut tasks = Stack::new();
    for parameter in types {
        for bound in &parameter.bounds {
            k.unit()?;
            tasks.push(Task::Bound(bound, counts));
        }
    }
    run(
        tasks,
        Some(DeclarationLookup::Canonical(declarations)),
        NestedScope::EnclosingDeclaration,
        k,
    )
}

/// Validate explicit callable syntax without inventing external declaration bodies.
#[cfg(any(
    test,
    feature = "semantic-cpp",
    feature = "semantic-kotlin",
    feature = "semantic-rust",
    feature = "semantic-swift"
))]
pub(in crate::semantic::target_resource) fn structural_signature(
    signature: &DeclSignature,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(
        signature,
        SignatureScope::Local { self_type: false },
    ));
    run(tasks, None, NestedScope::LocalSignature, k)
}

#[cfg(test)]
mod source_nested_tests;
