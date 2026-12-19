//! Final namespace checks over cached folds of admitted names.
use super::{
    lookup::{Index, component, lower_bound},
    *,
};

pub(in crate::semantic::target_binding_plan) struct Namespaces {
    planned: Vec<(Vec<u8>, OriginId)>,
    generated: Index,
    native: Index,
}
impl Namespaces {
    pub(in crate::semantic::target_binding_plan) fn new(
        count: usize,
        inputs: &TargetBindingInputsV1<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let resource = inputs.resource.admitted_data();
        k.admit_items(count as u64)?;
        let mut planned = Vec::new();
        planned.try_reserve_exact(count).map_err(|_| R::Limit)?;
        Ok(Self {
            planned,
            generated: Index::new(&resource.symbol_bindings, k, |row, k| {
                let token = k.path_key(&row.target.name)?;
                folded_key(&inputs.package.package, &row.target.module, &token, k)
            })?,
            native: Index::new(&resource.request.native_exports, k, |export, k| {
                Ok(k.path_key(&export.name)?)
            })?,
        })
    }

    pub(in crate::semantic::target_binding_plan) fn validate(
        &mut self,
        name: &Name<'_>,
        inputs: &TargetBindingInputsV1<'_>,
        k: &mut Kernel<'_, '_>,
        context: &Context,
    ) -> Result<(), E> {
        let token = k.path_key(name.name)?;
        let key = folded_key(name.package, name.module, &token, k)?;
        let slot = lower_bound(&self.planned, &key, k, |row| &row.0)?;
        match self.planned.get(slot) {
            Some((prior, origin)) if k.compare_bytes(prior, &key)?.is_eq() => {
                context.collision(*origin);
                return Err(E::NameCollision);
            }
            _ => {}
        }
        // Independent occupied facts retain the original comparison order,
        // including when a different package makes folding unnecessary.
        occupied_namespace(name, inputs, k, context)?;

        let resource = inputs.resource.admitted_data();
        let mut first = None;
        for ordinal in self.generated.matching(&key, k)? {
            k.unit()?;
            let generated = &resource.symbol_bindings[*ordinal];
            if matches!(name.emitted, Some(emitted) if k.equal(emitted, &generated.target)?) {
                continue;
            }
            first = Some(first.map_or(*ordinal, |prior: usize| prior.min(*ordinal)));
        }
        if let Some(ordinal) = first {
            context.collision(resource.symbol_bindings[ordinal].origin);
            return Err(E::NameCollision);
        }
        let mut first = None;
        for ordinal in self.native.matching(&token, k)? {
            k.unit()?;
            first = Some(first.map_or(*ordinal, |prior: usize| prior.min(*ordinal)));
        }
        if let Some(ordinal) = first {
            let export = &resource.request.native_exports[ordinal];
            let node = k
                .find(&resource.request.graph.nodes, &export.callable, |node| {
                    &node.id
                })?
                .ok_or(R::MissingReference)?;
            context.collision(node.origin);
            return Err(E::NameCollision);
        }
        for _ in slot..self.planned.len() {
            k.unit()?;
        }
        self.planned.insert(slot, (key, name.origin));
        Ok(())
    }
}

fn folded_key(
    package: &NativePackageRef,
    module: &[String],
    token: &[u8],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    let mut key = Vec::new();
    component(&mut key, token, k)?;
    component(&mut key, &k.key(package)?, k)?;
    for part in module {
        let folded = k.path_key(part)?;
        component(&mut key, &folded, k)?;
    }
    Ok(key)
}
