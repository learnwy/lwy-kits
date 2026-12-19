//! Reserve the entire possible disposal frontier before adopting substituted trees.
use super::{BindingDeclarationInputV1, ConcreteBindingKeyV1, E, selected};
use crate::semantic::request::*;
use crate::semantic::target_resource::{
    TargetResourceReadErrorV1 as R,
    wire::closed_wire::{Cleanup, Kernel, Stack},
};

#[derive(Clone, Copy)]
enum Substitution {
    Apply,
    Preserve,
}
enum Task<'a> {
    Signature(&'a DeclSignature, Substitution),
    Type(&'a DeclType, Substitution),
}

fn types<'a>(
    values: &'a [DeclType],
    substitute: Substitution,
    tasks: &mut Stack<Task<'a>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.admit_items(values.len() as u64).map_err(|_| R::Limit)?;
    for value in values {
        k.unit()?;
        tasks.push(Task::Type(value, substitute));
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn reserve<'a>(
    template: &'a DeclSignature,
    key: &'a ConcreteBindingKeyV1,
    input: &BindingDeclarationInputV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<Cleanup, E> {
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(template, Substitution::Apply));
    let mut nodes = 0usize;
    while let Some(task) = tasks.pop() {
        k.unit()?;
        match task {
            Task::Signature(signature, substitute) => {
                // Binder metadata is discarded unchanged, before substitution starts.
                for parameter in &signature.type_parameters {
                    k.unit()?;
                    for bound in &parameter.bounds {
                        k.unit()?;
                        types(&bound.arguments, Substitution::Preserve, &mut tasks, k)?;
                    }
                }
                tasks.push(Task::Type(&signature.returns, substitute));
                for parameter in &signature.parameters {
                    k.unit()?;
                    tasks.push(Task::Type(&parameter.ty, substitute));
                }
            }
            Task::Type(value, substitute) => {
                nodes = nodes.checked_add(1).ok_or(R::Limit)?;
                match value {
                    DeclType::SelfType if matches!(substitute, Substitution::Apply) => {
                        tasks.push(Task::Type(
                            input.self_type.ok_or(E::SignatureMismatch)?,
                            Substitution::Preserve,
                        ));
                    }
                    DeclType::Parameter(index) if matches!(substitute, Substitution::Apply) => {
                        let DeclArgument::Type(actual) =
                            selected(input.type_arguments, *index, &key.arguments)?
                        else {
                            return Err(E::SignatureMismatch);
                        };
                        tasks.push(Task::Type(actual, Substitution::Preserve));
                    }
                    DeclType::Named { args, .. } => {
                        k.admit_items(args.len() as u64).map_err(|_| R::Limit)?;
                        for argument in args {
                            k.unit()?;
                            if let DeclArgument::Type(value) = argument {
                                tasks.push(Task::Type(value, substitute));
                            }
                        }
                    }
                    DeclType::Tuple(values) => types(values, substitute, &mut tasks, k)?,
                    DeclType::Callable(signature) => {
                        tasks.push(Task::Signature(signature, substitute));
                    }
                    DeclType::Parameter(_) | DeclType::SelfType => {}
                }
            }
        }
    }
    // Every pending declaration in Cleanup is a distinct node in this counted
    // forest. Original placeholders are overcounted; each actual replacement is
    // counted again for every occurrence, without recursively substituting it.
    // Thus neither a wide frontier nor repeated Self can exceed the reserve.
    let slots = nodes.checked_mul(2).ok_or(R::Limit)?;
    k.admit_items(u64::try_from(slots).map_err(|_| R::Limit)?)
        .map_err(|_| R::Limit)?;
    Ok(Cleanup::new(nodes)?)
}
