//! Checked instance placement never supplies the independently emitted role ABI.
mod placements;
use super::super::super::role_text::{RuntimeNames, TypeName};
use crate::semantic::render::typescript::batch::binding_batch::{
    self, BindingBatchInput, BindingDeclarations,
};
use super::binding_modules::{self, BindingModule};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};
pub(in crate::semantic::render::typescript::package) use placements::plan as modules;

pub(in crate::semantic::render::typescript::package) fn emit<'f>(
    prepared: &PreparedTargetBindingV1<'_>,
    context: &TargetBindingPreContextV1<'f>,
    modules: &mut [BindingModule<'_>],
    types: &[TypeName<'_>],
    runtime: &RuntimeNames<'_>,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<BindingDeclarations<'f>>, SourceTypeRenderErrorV1> {
    let selected = prepared.read_with_work(owner)?;
    let locations = placements::plan(&selected.plan.instances, context.structural, owner)?;
    owner.with_wire(
        context.request,
        |k| {
            if locations.len() != modules.len() {
                return Err(E::MissingReference);
            }
            for location in &locations {
                let mut found = false;
                for module in modules.iter() {
                    k.unit()?;
                    if k.equal(location.module, module.module)? {
                        if found {
                            return Err(E::DuplicateKey);
                        }
                        if !k.equal(&location.path, module.path)? {
                            return Err(E::SymbolMismatch);
                        }
                        found = true;
                    }
                }
                if !found {
                    return Err(E::MissingReference);
                }
            }
            Ok(())
        },
        rejected,
    )?;
    let mut declarations = reserve(selected.plan.instances.len(), owner)?;
    for instance in &selected.plan.instances {
        owner.unit()?;
        // The checked candidate fixes placement and convention. All parameter,
        // return and control syntax comes from the separate original facts.
        let operation = owner.with_wire(
            context.request,
            |k| {
                let mut found = None;
                for operation in context.facts.operations {
                    k.unit()?;
                    if k.equal(operation.key, &instance.key)? {
                        if found.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        if !k
                            .compare_bytes(operation.leaf.as_bytes(), instance.leaf.as_bytes())?
                            .is_eq()
                        {
                            return Err(E::ProjectionMismatch);
                        }
                        found = Some(operation);
                    }
                }
                found.ok_or(E::MissingReference)
            },
            rejected,
        )?;
        let first = instance
            .roles
            .first()
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference)))?;
        let (path, frame) = owner.with_wire(
            context.request,
            |k| {
                let mut path = None;
                for module in modules.iter() {
                    k.unit()?;
                    if k.equal(module.module, &first.target.module)? {
                        if path.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        path = Some(module.path);
                    }
                }
                let frame = if let Some(control) = operation.control {
                    let frame = k
                        .find(&draft.types().api.frames, &control.frame, |frame| {
                            &frame.symbol
                        })?
                        .ok_or(E::MissingReference)?;
                    Some(frame.type_symbol.name.as_str())
                } else {
                    None
                };
                Ok((path.ok_or(E::MissingReference)?, frame))
            },
            rejected,
        )?;
        let origin = instance
            .origins
            .first()
            .copied()
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference)))?;
        let batch = binding_batch::emit(
            &BindingBatchInput {
                operation,
                convention: instance.convention,
                placements: &instance.roles,
                origin,
                path,
                types,
                runtime,
                frame,
                imports: &[],
            },
            owner,
        )?;
        let actual = binding_modules::collect(batch, modules, &mut draft.output, owner)?;
        // S7 consumes these independent actual role/control records. Their
        // bytes, spans and origins were already retained by collect; they are
        // not extra type/API/frame/Range symbols in the S6 type resource.
        declarations.push(actual.declarations);
    }
    owner.poll()?;
    Ok(declarations)
}
