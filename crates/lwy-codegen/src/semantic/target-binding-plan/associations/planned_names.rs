use super::*;
/// Planned names are checked without fabricated emission symbols or spans.
pub(in crate::semantic::target_binding_plan) fn planned_names(
    plan: &TargetBindingPlanV1,
    inputs: &super::super::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    let mut names = Vec::new();
    for instance in &plan.instances {
        k.unit()?;
        context.at(instance.origins[0]);
        let stem = super::super::symbols::stem(&instance.leaf, &instance.key, k)?;
        for role in &instance.roles {
            k.unit()?;
            if role.target.kind != instance.selection.target.kind {
                return Err(R::SymbolMismatch.into());
            }
            if !super::super::syntax::same(
                &role.target.name,
                &super::super::symbols::token(&stem, role.role, k)?,
                k,
            )? {
                return Err(R::SymbolMismatch.into());
            }
            if names.len() == names.capacity() {
                for _ in &names {
                    k.unit()?;
                }
            }
            names.try_reserve(1).map_err(|_| R::Limit)?;
            names.push(Name {
                emitted: None,
                package: &role.target.package,
                module: &role.target.module,
                name: &role.target.name,
                origin: instance.origins[0],
            });
        }
        if let Some(control) = &instance.control {
            for ty in &control.types {
                k.unit()?;
                if names.len() == names.capacity() {
                    for _ in &names {
                        k.unit()?;
                    }
                }
                names.try_reserve(1).map_err(|_| R::Limit)?;
                names.push(Name {
                    emitted: None,
                    package: &ty.target.package,
                    module: &ty.target.module,
                    name: &ty.target.name,
                    origin: instance.origins[0],
                });
            }
        }
    }
    for (index, name) in names.iter().enumerate() {
        context.at(name.origin);
        k.unit()?;
        if !k.equal(name.package, &inputs.package.package)?
            && !k.contains(&inputs.package.dependencies, name.package)?
        {
            return Err(R::HelperMismatch.into());
        }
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
        for other in &names[..index] {
            if same_namespace(name, other, k)? {
                context.collision(other.origin);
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
        for export in &inputs.view.request.native_exports {
            k.unit()?;
            let a = k.path_key(name.name)?;
            let b = k.path_key(&export.name)?;
            if k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
                let node = k
                    .find(&inputs.view.request.graph.nodes, &export.callable, |n| {
                        &n.id
                    })?
                    .ok_or(R::MissingReference)?;
                context.collision(node.origin);
                return Err(E::NameCollision);
            }
        }
    }
    Ok(())
}
