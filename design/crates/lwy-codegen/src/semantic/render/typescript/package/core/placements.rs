//! Artifact paths come from the explicit source-module/package association.
use super::{model::*, names};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript::package) fn factory_path(
    export: &TargetSymbol,
    options: &TargetRenderOptionsV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<String, SourceTypeRenderErrorV1> {
    module_path(&export.package, &export.module, options, owner)
}

/// Role and control declarations use the same exact module-to-root association.
pub(in crate::semantic::render::typescript::package) fn module_path<'r>(
    package: &NativePackageRef,
    target: &Vec<String>,
    options: &TargetRenderOptionsV1,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<String, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            if !k.equal(package, &options.package.package)? {
                return Err(E::SymbolMismatch);
            }
            let mut selected = None;
            for module in &request.module_names {
                k.unit()?;
                if k.equal(&module.target, target)? {
                    let root = k
                        .find(&options.package.module_roots, &module.module, |root| {
                            &root.module
                        })?
                        .ok_or(E::MissingReference)?;
                    if selected.is_some() {
                        return Err(E::DuplicateKey);
                    }
                    selected = Some(root);
                }
            }
            names::path(&selected.ok_or(E::MissingReference)?.path, k)
        },
        rejected,
    )
}
