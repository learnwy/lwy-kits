//! Finite role/control target modules resolve through their real source-module roots.
use crate::semantic::render::typescript::package::core::{model::*, placements};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) struct ModuleLocation<'a> {
    pub module: &'a Vec<String>,
    pub path: String,
}

pub(in crate::semantic::render::typescript::package) fn plan<'a>(
    instances: &'a [BindingInstanceV1],
    options: &TargetRenderOptionsV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<ModuleLocation<'a>>, SourceTypeRenderErrorV1> {
    let mut count = 0usize;
    for instance in instances {
        owner.unit()?;
        count = count
            .checked_add(instance.roles.len())
            .and_then(|count| {
                count.checked_add(
                    instance
                        .control
                        .as_ref()
                        .map_or(0, |control| control.types.len()),
                )
            })
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    }
    let mut modules = reserve(count, owner)?;
    for instance in instances {
        for role in &instance.roles {
            owner.unit()?;
            insert(
                &role.target.package,
                &role.target.module,
                options,
                &mut modules,
                owner,
            )?;
        }
        if let Some(control) = &instance.control {
            for ty in &control.types {
                owner.unit()?;
                insert(
                    &ty.target.package,
                    &ty.target.module,
                    options,
                    &mut modules,
                    owner,
                )?;
            }
        }
    }
    Ok(modules)
}

fn insert<'a>(
    package: &NativePackageRef,
    module: &'a Vec<String>,
    options: &TargetRenderOptionsV1,
    modules: &mut Vec<ModuleLocation<'a>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let path = placements::module_path(package, module, options, owner)?;
    let request = owner.request();
    for prior in modules.iter() {
        let same = owner.with_wire(
            request,
            |k| {
                let same_module = k.equal(module, prior.module)?;
                let left = k.path_key(&path)?;
                let right = k.path_key(&prior.path)?;
                let same_path = k.compare_bytes(&left, &right)?.is_eq();
                if same_module {
                    if !k.equal(&path, &prior.path)? {
                        return Err(E::SymbolMismatch);
                    }
                    return Ok(true);
                }
                if same_path {
                    return Err(E::SymbolMismatch);
                }
                Ok(false)
            },
            rejected,
        )?;
        if same {
            return Ok(());
        }
    }
    modules.push(ModuleLocation { module, path });
    Ok(())
}
