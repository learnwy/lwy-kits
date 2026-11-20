//! Explicit public package imports and local type-only storage declarations.
#[cfg(test)]
use super::super::super::{text::TypeScriptTokenV1, tokens::Tokens, type_text::StorageNames};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) const PORTS: StorageNames<'static> =
    StorageNames {
        root: "LwyValue",
        owned: "LwyOwned",
        token: "LwyRuntimeToken",
        presence: "LwyPresence",
        scalars: super::super::super::scalar_image::ScalarPorts {
            values: "LwyValues",
            standard: "LwyStandard",
        },
    };
pub(in crate::semantic::render::typescript::package) fn package<'r, 'a>(
    options: &'a TargetRenderOptionsV1,
    entry: &str,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<&'a NativePackageRef, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut found = None;
            for dependency in &options.package.dependencies {
                k.unit()?;
                if k.compare_bytes(dependency.public_entry.as_bytes(), entry.as_bytes())
                    .map_err(|_| E::Limit)?
                    .is_eq()
                {
                    if found.is_some() || dependency.ecosystem != PackageEcosystemV1::Npm {
                        return Err(E::HelperMismatch);
                    }
                    found = Some(dependency);
                }
            }
            found.ok_or(E::MissingReference)
        },
        rejected,
    )
}
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn declarations<'r, 'a>(
    options: &'a TargetRenderOptionsV1,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    let values = package(options, "@learnwy/app-core/values", owner)?;
    let runtime = package(options, "@learnwy/app-core/runtime", owner)?;
    let standard = package(options, "@learnwy/app-core/std", owner)?;
    let mut tokens = Tokens::new();
    for (prefix, dependency) in [
        ("import type {Value as LwyValue} from ", values),
        ("import type {Owned as LwyOwned} from ", runtime),
        ("import type {AbsenceValue as LwyAbsence} from ", standard),
        ("import type * as LwyValues from ", values),
        ("import type * as LwyStandard from ", standard),
    ] {
        tokens.syntax(prefix, owner)?;
        tokens.string(&dependency.public_entry, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    tokens.syntax("type LwyPresence<T>=LwyAbsence<T,\"presence\">;declare class LwyRuntimeToken<T>{private constructor();private readonly value:T;}\n", owner)?;
    Ok(tokens.finish())
}
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn module_import<'r, 'a>(
    tokens: &mut Tokens<'a>,
    module: &'a str,
    local: &'a str,
    name: &'a str,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("import type {", owner)?;
    tokens.identifier(name, owner)?;
    tokens.syntax(" as ", owner)?;
    tokens.identifier(local, owner)?;
    tokens.syntax("} from ", owner)?;
    tokens.string(module, owner)?;
    tokens.syntax(";\n", owner)
}
pub(in crate::semantic::render::typescript::package) fn helper_imports(
    options: &TargetRenderOptionsV1,
    inputs: &crate::semantic::target_resource::TargetResourceInputsV1,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    draft.parts().1.helper_imports = reserve(options.bindings.len(), owner)?;
    owner.with_wire(
        request,
        |k| {
            for binding in &options.bindings {
                k.unit()?;
                let contract = k
                    .find(
                        &request.helper_contracts,
                        &binding.requirement.contract_id,
                        |contract| &contract.id,
                    )?
                    .ok_or(E::HelperMismatch)?;
                if !k.equal(&contract.revision, &binding.requirement.revision)? {
                    return Err(E::HelperMismatch);
                }
                let callable = k
                    .find(&contract.symbols, &binding.symbol_id, |symbol| &symbol.id)?
                    .ok_or(E::HelperMismatch)?;
                if !k.equal(&callable.signature, &binding.declaration)? {
                    return Err(E::HelperMismatch);
                }
                let mut source_package = None;
                for declaration in &inputs.declarations {
                    k.unit()?;
                    if let crate::semantic::target_resource::DeclarationBodyV1::Callable {
                        signature,
                    } = &declaration.body
                    {
                        if k.equal(signature, &binding.declaration)? {
                            if let Some(previous) = source_package {
                                if !k.equal(previous, &declaration.symbol.module.package)? {
                                    return Err(E::HelperMismatch);
                                }
                            }
                            source_package = Some(&declaration.symbol.module.package);
                        }
                    }
                }
                let source_package = source_package.ok_or(E::MissingReference)?;
                let key = crate::semantic::target_resource::HelperKeyV1 {
                    contract_id: k.copy(&contract.id)?,
                    revision: k.copy(&contract.revision)?,
                    symbol: k.copy(&binding.symbol_id)?,
                };
                let abi = match &binding.abi {
                    BoundaryAbi::LanguageModule { .. } => None,
                    BoundaryAbi::Native { contract } => Some(k.copy(contract)?),
                };
                let package = k.copy(source_package)?;
                let public_entry = k.copy(&binding.target.package.public_entry)?;
                let module = k.copy(&binding.target.module)?;
                let name = k.copy(&binding.target.name)?;
                let declaration = k.copy(&binding.declaration)?;
                draft.parts().1.helper_imports.push(
                    crate::semantic::target_resource::HelperImportV1 {
                        key,
                        declaration,
                        abi,
                        convention: binding.convention,
                        package,
                        public_entry,
                        module,
                        name,
                    },
                );
            }
            Ok(())
        },
        rejected,
    )
}
