//! Resource, actual emitted declarations, namespace and finite artifact joins.
use super::diagnostics::Context;
use super::*;
use crate::semantic::{
    graph::*,
    render_control::render_digest_v1,
    target_resource::{ArtifactRefV1, TargetResourceReadErrorV1 as R, closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
pub(super) fn artifact(
    reference: &ArtifactRefV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.path(&reference.path)?;
    let bytes = inputs.artifacts.get(&reference.path).ok_or(R::Integrity)?;
    let digest = k.digest(bytes).map_err(|_| R::Limit)?;
    if reference.bytes != bytes.len() as u64 || !k.equal(&digest, &reference.content)? {
        return Err(R::Integrity.into());
    }
    Ok(())
}
fn declared<'a>(
    package: &NativePackageRef,
    module: &[String],
    name: &str,
    inputs: &TargetBindingInputsV1<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a BindingArtifactInputV1<'a>, E> {
    if !k.equal(package, &inputs.package.package)?
        && !k.contains(&inputs.package.dependencies, package)?
    {
        return Err(R::HelperMismatch.into());
    }
    let mut found = None;
    for item in inputs.declarations_in_artifacts {
        k.unit()?;
        if k.equal(item.package, package)?
            && modules(module, &item.symbol.module, k)?
            && super::syntax::same(name, &item.symbol.name, k)?
        {
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(item);
        }
    }
    let item = found.ok_or(R::SymbolMismatch)?;
    let resource = inputs.resource.admitted_data();
    let file = k
        .find(&resource.artifacts, &item.symbol.artifact, |a| &a.path)?
        .ok_or(R::Integrity)?;
    if !matches!(
        file.kind,
        crate::semantic::symbol::ArtifactKind::TargetSource
            | crate::semantic::symbol::ArtifactKind::Header
    ) {
        return Err(R::SymbolMismatch.into());
    }
    artifact(file, inputs, k)?;
    let bytes = inputs.artifacts.get(&file.path).ok_or(R::Integrity)?;
    k.unit()?;
    if item.declaration_start >= item.declaration_end
        || item.declaration_end > bytes.len() as u64
        || k.find(&resource.origins.entries, &item.origin, |o| &o.id)?
            .is_none()
    {
        return Err(R::SymbolMismatch.into());
    }
    for boundary in [item.declaration_start, item.declaration_end] {
        k.unit()?;
        if let Some(byte) = bytes.get(boundary as usize) {
            if byte & 0xc0 == 0x80 {
                return Err(R::SymbolMismatch.into());
            }
        }
    }
    // Existing type-operation associations, when shared, must remain identical.
    if let Some(actual) = k.find(&resource.symbol_bindings, item.symbol, |s| &s.target)? {
        if actual.declaration_start != item.declaration_start
            || actual.declaration_end != item.declaration_end
            || actual.origin != item.origin
        {
            return Err(R::SymbolMismatch.into());
        }
    }
    Ok(item)
}
fn modules(a: &[String], b: &[String], k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !super::syntax::same(a, b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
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
pub(super) fn validate(
    plan: &TargetBindingPlanV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    let resource = inputs.resource.admitted_data();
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
    for instance in &plan.instances {
        context.at(instance.origins[0]);
        let stem = super::symbols::stem(&instance.leaf, &instance.key, k)?;
        for role in &instance.roles {
            k.unit()?;
            if !super::syntax::same(
                &role.target.name,
                &super::symbols::token(&stem, role.role, k)?,
                k,
            )? {
                return Err(R::SymbolMismatch.into());
            }
            let actual = declared(
                &role.target.package,
                &role.target.module,
                &role.target.name,
                inputs,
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
                let canonical = super::key::canonical(key, k)?;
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
            super::closure::requirement(&instance.selection.requirement, inputs.helpers, k)?;
        let import = resource.helper_imports.iter();
        let mut matched = 0;
        for import in import {
            k.unit()?;
            if super::syntax::same(&import.key.contract_id, &contract.id, k)?
                && super::syntax::same(&import.key.symbol, &instance.selection.symbol_id, k)?
            {
                if !k.equal(&import.key.revision, &contract.revision)?
                    || !k.equal(&import.declaration, &instance.selection.declaration)?
                    || !modules(&import.module, &instance.selection.target.module, k)?
                    || !super::syntax::same(&import.name, &instance.selection.target.name, k)?
                    || !super::syntax::same(
                        &import.public_entry,
                        &instance.selection.target.package.public_entry,
                        k,
                    )?
                    || import.convention != instance.convention
                {
                    return Err(R::HelperMismatch.into());
                }
                matched += 1;
            }
        }
        if matched > 1 {
            return Err(R::HelperMismatch.into());
        }
    }
    for (index, name) in names.iter().enumerate() {
        context.at(name.origin);
        k.unit()?;
        let available = u64::from(inputs.package.symbol_limit.min(inputs.name_limits.token));
        if name.name.len() as u64 > available {
            context.limit(name.name.len() as u64, available);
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
            return Err(R::Limit.into());
        }
        for prior in &names[..index] {
            if same_namespace(name, prior, k)? {
                context.collision(prior.origin);
                return Err(E::NameCollision);
            }
        }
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
        if k.find(&resource.origins.entries, &name.origin, |o| &o.id)?
            .is_none()
        {
            return Err(R::MissingReference.into());
        }
    }
    for reference in &resource.artifacts {
        k.unit()?;
        if reference.path.len() as u64 > inputs.name_limits.path {
            return Err(R::Limit.into());
        }
        artifact(reference, inputs, k)?;
    }
    Ok(())
}

mod planned_names;
pub(super) use planned_names::planned_names;
