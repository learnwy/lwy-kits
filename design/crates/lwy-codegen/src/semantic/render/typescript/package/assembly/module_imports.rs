//! Exact dependency strings own storage until borrowed import tokens are consumed.
use super::super::super::{
    names::GraphName, role_text::RuntimeNames, text::TypeScriptTokenV1, tokens::Tokens,
};
use super::{imports, json::Json};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, SymbolBindingV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) const RUNTIME: RuntimeNames<'static> =
    RuntimeNames {
        context: "LwyContext",
        call: "LwyCall",
        action: "LwyAction",
        cleanup: "LwyCleanup",
    };
pub(in crate::semantic::render::typescript::package) enum ModuleImports<'a> {
    Existing,
    Emit(PrefixPlan<'a>),
}
pub(in crate::semantic::render::typescript::package) struct PrefixPlan<'a> {
    runtime: &'a NativePackageRef,
    values: &'a NativePackageRef,
    graph: Vec<(String, &'a GraphName)>,
    support_module: Option<String>,
    support: &'a [String],
}
pub(in crate::semantic::render::typescript::package) fn plan<'a>(
    options: &'a TargetRenderOptionsV1,
    module: &Vec<String>,
    path: &String,
    graph: &'a [GraphName],
    support: &'a [String],
    support_path: Option<&String>,
    output: &TargetTypesV1,
    bindings: &[SymbolBindingV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ModuleImports<'a>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    let existing = owner.with_wire(
        request,
        |k| {
            for operation in &output.api.operations {
                k.unit()?;
                if !k.equal(&operation.target.artifact, path)? {
                    continue;
                }
                if !k.equal(&operation.target.module, module)? {
                    return Err(E::SymbolMismatch);
                }
                for binding in bindings {
                    k.unit()?;
                    if k.equal(&binding.target, &operation.target)? {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        },
        rejected,
    )?;
    if existing {
        return Ok(ModuleImports::Existing);
    }
    let has_type_module = owner.with_wire(
        request,
        |k| {
            let mut found = false;
            for symbol in &output.rendered.symbols {
                k.unit()?;
                if k.equal(&symbol.target.artifact, path)? {
                    if !k.equal(&symbol.target.module, module)? {
                        return Err(E::SymbolMismatch);
                    }
                    found = true;
                }
            }
            for alias in &output.rendered.alias_symbols {
                k.unit()?;
                if k.equal(&alias.emitted.artifact, path)? {
                    if !k.equal(&alias.emitted.module, module)? {
                        return Err(E::SymbolMismatch);
                    }
                    found = true;
                }
            }
            Ok(found)
        },
        rejected,
    )?;
    let mut dependencies = reserve(if has_type_module { 0 } else { graph.len() }, owner)?;
    if !has_type_module {
        for name in graph {
            owner.unit()?;
            let Some(stem) = name.artifact.strip_suffix(".ts") else {
                return owner.reject(rejected(E::SymbolMismatch));
            };
            dependencies.push((Json::path("#lwy/", stem, ".js", owner)?, name));
        }
    }
    let support_module = if support.is_empty() {
        None
    } else {
        let Some(path) = support_path else {
            return owner.reject(rejected(E::MissingReference));
        };
        let Some(stem) = path.strip_suffix(".ts") else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        Some(Json::path("#lwy/", stem, ".js", owner)?)
    };
    Ok(ModuleImports::Emit(PrefixPlan {
        runtime: imports::package(options, "@learnwy/app-core/runtime", owner)?,
        values: imports::package(options, "@learnwy/app-core/values", owner)?,
        graph: dependencies,
        support_module,
        support,
    }))
}
impl ModuleImports<'_> {
    pub(in crate::semantic::render::typescript::package) fn tokens<'a>(
        &'a self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
        let Self::Emit(plan) = self else {
            return Ok(vec![]);
        };
        let mut tokens = Tokens::new();
        for (name, local, package) in [
            ("CallContextV1", RUNTIME.context, plan.runtime),
            ("CleanupStep", RUNTIME.cleanup, plan.runtime),
            ("FrameAction", RUNTIME.action, plan.runtime),
            ("Call", RUNTIME.call, plan.values),
        ] {
            imports::module_import(&mut tokens, &package.public_entry, local, name, owner)?;
        }
        for (module, name) in &plan.graph {
            owner.unit()?;
            imports::module_import(&mut tokens, module, &name.local, &name.local, owner)?;
        }
        if let Some(module) = &plan.support_module {
            for name in plan.support {
                owner.unit()?;
                imports::module_import(&mut tokens, module, name, name, owner)?;
            }
        }
        Ok(tokens.finish())
    }
}
