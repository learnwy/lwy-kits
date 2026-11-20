//! Resource, actual emitted declarations, namespace and finite artifact joins.
use super::super::diagnostics::Context;
use super::super::*;
use crate::semantic::{
    graph::*,
    target_resource::{
        TargetResourceReadErrorV1 as R, VerifiedAssemblyArtifacts, wire::closed_wire::*,
    },
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
mod lookup;
mod namespaces;
use lookup::Lookups;
use namespaces::Namespaces;
mod artifacts;
pub(in crate::semantic::target_binding_plan) use artifacts::artifact;
use artifacts::{declared, modules, verified_bytes};

struct Name<'a> {
    emitted: Option<&'a crate::semantic::symbol::EmittedSymbol>,
    package: &'a NativePackageRef,
    module: &'a [String],
    name: &'a str,
    origin: OriginId,
}
fn same_namespace(a: &Name<'_>, b: &Name<'_>, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if !k.equal(a.package, b.package)? || a.module.len() != b.module.len() {
        return Ok(false);
    }
    for (a, b) in a.module.iter().zip(b.module) {
        let a = k.path_key(a)?;
        let b = k.path_key(b)?;
        if !k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Ok(false);
        }
    }
    let a = k.path_key(a.name)?;
    let b = k.path_key(b.name)?;
    Ok(k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq())
}
pub(in crate::semantic::target_binding_plan) fn validate(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    verified: Option<&VerifiedAssemblyArtifacts<'_>>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    let resource = inputs.resource.admitted_data();
    // Eager keys must fit the same Wire ceiling that admitted the resource.
    let verified = verified.filter(|proof| {
        k.byte_limit() >= resource.request.limits.artifact_bytes
            && proof.matches(inputs.resource, inputs.artifacts)
    });
    let mut names = Vec::new();
    let mut count = 0usize;
    for instance in &plan.instances {
        k.unit()?;
        count = count
            .checked_add(instance.roles.len())
            .and_then(|n| n.checked_add(instance.control.as_ref().map_or(0, |c| c.types.len())))
            .ok_or(R::Limit)?;
    }
    k.admit_items(count as u64).map_err(|_| R::Limit)?;
    names.try_reserve_exact(count).map_err(|_| R::Limit)?;
    if count != inputs.declarations_in_artifacts.len() {
        return Err(R::SymbolMismatch.into());
    }
    let mut lookup = None;
    for instance in &plan.instances {
        context.at(instance.origins[0]);
        let stem = super::super::symbols::stem(&instance.leaf, &instance.key, k)?;
        if verified.is_some() && lookup.is_none() {
            lookup = Some(Lookups::new(inputs, k)?);
        }
        for role in &instance.roles {
            k.unit()?;
            if !super::super::syntax::same(
                &role.target.name,
                &super::super::symbols::token(&stem, role.role, k)?,
                k,
            )? {
                return Err(R::SymbolMismatch.into());
            }
            let actual = declared(
                &role.target.package,
                &role.target.module,
                &role.target.name,
                inputs,
                lookup.as_ref(),
                k,
            )?;
            let BindingArtifactDeclarationV1::Role(declaration) = actual.declaration else {
                return Err(E::ControlMismatch);
            };
            if !k.equal(declaration, role)? {
                return Err(E::ControlMismatch);
            }
            names.push(Name {
                emitted: Some(actual.symbol),
                package: &role.target.package,
                module: &role.target.module,
                name: &role.target.name,
                origin: instance.origins[0],
            });
        }
        if let Some(control) = &instance.control {
            for ty in &control.types {
                k.unit()?;
                let actual = declared(
                    &ty.target.package,
                    &ty.target.module,
                    &ty.target.name,
                    inputs,
                    lookup.as_ref(),
                    k,
                )?;
                let emitted_symbol = actual.symbol;
                let BindingArtifactDeclarationV1::Control {
                    key,
                    role,
                    plan: actual,
                } = actual.declaration
                else {
                    return Err(E::ControlMismatch);
                };
                let canonical = super::super::key::canonical(key, k)?;
                if role != ty.role
                    || !k.equal(canonical.get(), &instance.key)?
                    || !super::controls::same_control(actual, control, k)?
                {
                    return Err(E::ControlMismatch);
                }
                names.push(Name {
                    emitted: Some(emitted_symbol),
                    package: &ty.target.package,
                    module: &ty.target.module,
                    name: &ty.target.name,
                    origin: instance.origins[0],
                });
            }
        }
        let (_, contract) =
            super::super::closure::requirement(&instance.selection.requirement, inputs.helpers, k)?;
        let mut matched = 0;
        if let Some(lookup) = &lookup {
            for ordinal in lookup.imports(&contract.id, &instance.selection.symbol_id, k)? {
                k.unit()?;
                validate_import(&resource.helper_imports[*ordinal], instance, contract, k)?;
                matched += 1;
            }
        } else {
            for import in &resource.helper_imports {
                k.unit()?;
                if super::super::syntax::same(&import.key.contract_id, &contract.id, k)?
                    && super::super::syntax::same(
                        &import.key.symbol,
                        &instance.selection.symbol_id,
                        k,
                    )?
                {
                    validate_import(import, instance, contract, k)?;
                    matched += 1;
                }
            }
        }
        if matched > 1 {
            return Err(R::HelperMismatch.into());
        }
    }
    let mut namespaces = None;
    for (index, name) in names.iter().enumerate() {
        context.at(name.origin);
        k.unit()?;
        let available = u64::from(inputs.package.symbol_limit.min(inputs.name_limits.token));
        if name.name.len() as u64 > available {
            context.limit(name.name.len() as u64, available);
            k.note_limit("token_bytes", name.name.len() as u64, available);
            return Err(R::Limit.into());
        }
        k.ident(name.name)?;
        let mut length = name.name.len() as u64;
        for part in name.module {
            k.ident(part)?;
            length = length
                .checked_add(part.len() as u64)
                .and_then(|n| n.checked_add(1))
                .ok_or(R::Limit)?;
        }
        if length > inputs.name_limits.qualified {
            context.limit(length, inputs.name_limits.qualified);
            k.note_limit("qualified_bytes", length, inputs.name_limits.qualified);
            return Err(R::Limit.into());
        }
        if verified.is_some() && namespaces.is_none() {
            namespaces = Some(Namespaces::new(names.len(), inputs, k)?);
        }
        if let Some(namespaces) = &mut namespaces {
            namespaces.validate(name, inputs, k, context)?;
        } else {
            for prior in &names[..index] {
                if same_namespace(name, prior, k)? {
                    context.collision(prior.origin);
                    return Err(E::NameCollision);
                }
            }
            occupied_namespace(name, inputs, k, context)?;
            for generated in &resource.symbol_bindings {
                let other = Name {
                    emitted: None,
                    package: &inputs.package.package,
                    module: &generated.target.module,
                    name: &generated.target.name,
                    origin: generated.origin,
                };
                if same_namespace(name, &other, k)? {
                    // `declared` already proved identical span and provenance for a shared symbol.
                    if let Some(emitted) = name.emitted {
                        if k.equal(emitted, &generated.target)? {
                            continue;
                        }
                    }
                    context.collision(generated.origin);
                    return Err(E::NameCollision);
                }
            }
            for export in &resource.request.native_exports {
                let left = k.path_key(name.name)?;
                let right = k.path_key(&export.name)?;
                if k.compare_bytes(&left, &right)
                    .map_err(|_| R::Limit)?
                    .is_eq()
                {
                    let node = k
                        .find(&resource.request.graph.nodes, &export.callable, |n| &n.id)?
                        .ok_or(R::MissingReference)?;
                    context.collision(node.origin);
                    return Err(E::NameCollision);
                }
            }
        }
        let origin = if let Some(lookup) = &lookup {
            lookup.origins.find(name.origin, k)?
        } else {
            k.find(&resource.origins.entries, &name.origin, |o| &o.id)?
        };
        if origin.is_none() {
            return Err(R::MissingReference.into());
        }
    }
    for reference in &resource.artifacts {
        k.unit()?;
        if reference.path.len() as u64 > inputs.name_limits.path {
            return Err(R::Limit.into());
        }
        if verified.is_some() {
            verified_bytes(reference, inputs, k)?;
        } else {
            artifact(reference, inputs, k)?;
        }
    }
    Ok(())
}

fn validate_import(
    import: &crate::semantic::target_resource::HelperImportV1,
    instance: &BindingInstanceV1,
    contract: &crate::semantic::request::HelperContract,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !k.equal(&import.key.revision, &contract.revision)?
        || !k.equal(&import.declaration, &instance.selection.declaration)?
        || !modules(&import.module, &instance.selection.target.module, k)?
        || !super::super::syntax::same(&import.name, &instance.selection.target.name, k)?
        || !super::super::syntax::same(
            &import.public_entry,
            &instance.selection.target.package.public_entry,
            k,
        )?
        || import.convention != instance.convention
    {
        return Err(R::HelperMismatch.into());
    }
    Ok(())
}

fn occupied_namespace(
    name: &Name<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    for occupied in inputs.occupied {
        k.unit()?;
        let other = Name {
            emitted: None,
            package: &occupied.package,
            module: &occupied.module,
            name: &occupied.name,
            origin: occupied.origin,
        };
        if same_namespace(name, &other, k)? {
            context.collision(other.origin);
            return Err(E::NameCollision);
        }
    }
    Ok(())
}

mod planned_names;
pub(in crate::semantic::target_binding_plan) use planned_names::planned_names;
