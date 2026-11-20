//! Module batches emit every original graph type and public transparent alias.
use super::super::super::{
    names::{GraphName, own_text},
    representation::TypeIr,
};
use crate::semantic::render::typescript::batch::type_batch::{self, AliasPlan, TypeBatchInput};
use crate::semantic::render::typescript::package::assembly::imports;
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::TypeEmissionRequest,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::TargetRenderOptionsV1,
};

pub(in crate::semantic::render::typescript::package) fn emit(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    types: &[TypeIr<'_>],
    names: &[GraphName],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let ports = &imports::PORTS;
    let common = imports::declarations(options, owner)?;
    for (position, name) in names.iter().enumerate() {
        owner.unit()?;
        let mut earlier = false;
        for old in &names[..position] {
            owner.unit()?;
            earlier |= owner
                .compare_bytes(old.artifact.as_bytes(), name.artifact.as_bytes())?
                .is_eq();
        }
        if earlier {
            continue;
        }
        let mut selected = reserve(types.len(), owner)?;
        let mut aliases = reserve(request.graph.aliases.len(), owner)?;
        let mut alias_names = reserve(request.graph.aliases.len(), owner)?;
        for ty in types {
            owner.unit()?;
            let target = names
                .iter()
                .find(|name| name.id == ty.id)
                .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference)))?;
            if owner
                .compare_bytes(target.artifact.as_bytes(), name.artifact.as_bytes())?
                .is_eq()
            {
                selected.push(ty);
            }
        }
        // Alias identity/origin stays separate from the underlying declaration.
        for alias in &request.graph.aliases {
            owner.unit()?;
            if alias.visibility != Visibility::Public {
                continue;
            }
            let Some(target) = names.iter().find(|name| name.id == alias.target) else {
                return owner.reject(rejected(E::MissingReference));
            };
            if !owner
                .compare_bytes(target.artifact.as_bytes(), name.artifact.as_bytes())?
                .is_eq()
            {
                continue;
            }
            let Some(local) = alias.symbol.declaration_path.last() else {
                return owner.reject(rejected(E::MissingReference));
            };
            alias_names.push(owner.with_wire(request, |k| own_text(local, k), rejected)?);
        }
        let mut next_alias = 0usize;
        for alias in &request.graph.aliases {
            owner.unit()?;
            if alias.visibility != Visibility::Public {
                continue;
            }
            let Some(target) = names.iter().find(|name| name.id == alias.target) else {
                return owner.reject(rejected(E::MissingReference));
            };
            if !owner
                .compare_bytes(target.artifact.as_bytes(), name.artifact.as_bytes())?
                .is_eq()
            {
                continue;
            }
            aliases.push(AliasPlan {
                source: alias,
                local: &alias_names[next_alias],
            });
            next_alias += 1;
        }
        let batch = type_batch::emit(
            &TypeBatchInput {
                path: &name.artifact,
                module: &name.module,
                types: &selected,
                names,
                aliases: &aliases,
                ports,
                imports: &common,
                glue_origin: name.origin,
            },
            owner,
        )?;
        let (output, projection) = draft.parts();
        output.rendered.files.push(batch.file);
        output.rendered.symbols.extend(batch.symbols);
        output.rendered.alias_symbols.extend(batch.aliases);
        output.rendered.origins.mappings.extend(batch.mappings);
        projection.symbol_bindings.extend(batch.bindings);
    }
    Ok(())
}
