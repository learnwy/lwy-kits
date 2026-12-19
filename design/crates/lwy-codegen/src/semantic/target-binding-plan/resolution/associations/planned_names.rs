use super::*;
use std::cmp::Ordering;

// The components of the existing namespace relation, folded once under Work.
struct Namespace {
    package: Vec<u8>,
    module: Vec<Vec<u8>>,
    token: Vec<u8>,
    origin: OriginId,
}
impl Namespace {
    fn new(name: &Name<'_>, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        let package = k.key(name.package)?;
        let mut module = Vec::new();
        k.admit_items(name.module.len() as u64)?;
        module
            .try_reserve_exact(name.module.len())
            .map_err(|_| R::Limit)?;
        for part in name.module {
            k.unit()?;
            module.push(k.path_key(part)?);
        }
        Ok(Self {
            package,
            module,
            token: k.path_key(name.name)?,
            origin: name.origin,
        })
    }

    fn compare(&self, other: &Self, k: &mut Kernel<'_, '_>) -> Result<Ordering, E> {
        let order = k.compare_bytes(&self.package, &other.package)?;
        if !order.is_eq() {
            return Ok(order);
        }
        k.unit()?;
        let order = self.module.len().cmp(&other.module.len());
        if !order.is_eq() {
            return Ok(order);
        }
        for (left, right) in self.module.iter().zip(&other.module) {
            k.unit()?;
            let order = k.compare_bytes(left, right)?;
            if !order.is_eq() {
                return Ok(order);
            }
        }
        Ok(k.compare_bytes(&self.token, &other.token)?)
    }
}
/// Planned names are checked without fabricated emission symbols or spans.
pub(in crate::semantic::target_binding_plan) fn planned_names(
    plan: &TargetBindingPlanV1,
    inputs: &super::super::super::semantic_inputs::SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
    context: &Context,
) -> Result<(), E> {
    let mut names = Vec::new();
    for instance in &plan.instances {
        k.unit()?;
        context.at(instance.origins[0]);
        // Preparation already canonicalized and checked this exact key.
        let stem = super::super::super::symbols::stem_canonical(&instance.leaf, &instance.key, k)?;
        for role in &instance.roles {
            k.unit()?;
            if role.target.kind != instance.selection.target.kind {
                return Err(R::SymbolMismatch.into());
            }
            if !super::super::super::syntax::same(
                &role.target.name,
                &super::super::super::symbols::token(&stem, role.role, k)?,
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
    let mut admitted: Vec<Namespace> = Vec::new();
    k.admit_items(names.len() as u64)?;
    admitted
        .try_reserve_exact(names.len())
        .map_err(|_| R::Limit)?;
    for name in &names {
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
        let namespace = Namespace::new(name, k)?;
        let mut low = 0;
        let mut high = admitted.len();
        while low < high {
            k.unit()?;
            let middle = low + (high - low) / 2;
            match admitted[middle].compare(&namespace, k)? {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => {
                    context.collision(admitted[middle].origin);
                    return Err(E::NameCollision);
                }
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
            let b = k.path_key(&export.name)?;
            if k.compare_bytes(&namespace.token, &b)?.is_eq() {
                let node = k
                    .find(&inputs.view.request.graph.nodes, &export.callable, |n| {
                        &n.id
                    })?
                    .ok_or(R::MissingReference)?;
                context.collision(node.origin);
                return Err(E::NameCollision);
            }
        }
        // Each displaced entry is admitted before the pre-reserved insertion.
        for _ in low..admitted.len() {
            k.unit()?;
        }
        admitted.insert(low, namespace);
    }
    Ok(())
}
