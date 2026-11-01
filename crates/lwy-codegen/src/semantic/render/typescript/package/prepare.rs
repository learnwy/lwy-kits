//! Adopt checked metadata and reserve recursive failure cleanup before emission.
use super::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{closed_wire::*, *},
    target_types::TargetTypeApiV1,
};

/// A bare stage owns no request binding or resource projection. The checked
/// lease remains live through all emission; only its final outer poll publishes.
pub(super) fn ordinary(
    view: &mut PreparedStructuralTargetTypeViewV1<'_, '_, '_, '_>,
) -> Result<super::output::TypeDraft, SourceTypeRenderErrorV1> {
    view.with_checked_graph(
        |graph, k| {
            let mut output = super::output::TypeDraft::empty(Cleanup::new(0)?);
            let types = output.write();
            types.api.schema = super::super::names::own_text("lwy.target-type-api", k)?;
            types.rendered.origins = k.copy(&graph.request().origins)?;
            types.rendered.origins.mappings.clear();
            Ok(output)
        },
        rejected,
    )
}

pub(super) fn draft(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    body: &GeneratedBodyPreInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    resource_draft(view, options, ApiSource::Generated(body), owner)
}

/// Original source/bound routes adopt their actual ordinary operation/layout API.
/// This stage copies only the supplied real request binding and checked closure;
/// final assembly still has to join every API symbol to emitted declarations.
pub(super) fn structural(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    api: &TargetTypeApiV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    resource_draft(view, options, ApiSource::Structural(api), owner)
}

enum ApiSource<'s, 'f> {
    Generated(&'s GeneratedBodyPreInputsV1<'f>),
    Structural(&'s TargetTypeApiV1),
}

fn resource_draft(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    api_source: ApiSource<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    view.with_checked_metadata(
        owner,
        |request, closure, _, k| {
            let declarations = k.key(&closure.declarations)?.len();
            let definitions = k.key(&closure.definitions)?.len();
            let layouts = k.key(&options.structural.layouts)?.len();
            let mut capacity = declarations
                .checked_add(definitions)
                .and_then(|n| n.checked_add(layouts))
                .ok_or(TargetResourceReadErrorV1::Limit)?;
            // A selected port may serve many concrete operation entries. Reserve
            // every actual signature copy, rather than only the unique port table.
            if let ApiSource::Generated(body) = &api_source {
                for definition in body.definitions {
                    k.unit()?;
                    if !matches!(definition.entry, GeneratedBodyEntryV1::TypeOperation { .. }) {
                        continue;
                    }
                    for selected in definition.helpers {
                        k.unit()?;
                        let bytes = match selected.signature {
                            GeneratedBodySignatureV1::Binding(signature) => k.key(signature)?.len(),
                            GeneratedBodySignatureV1::TypeOperation(signature) => {
                                k.key(signature)?.len()
                            }
                        };
                        capacity = capacity
                            .checked_add(bytes)
                            .ok_or(TargetResourceReadErrorV1::Limit)?;
                    }
                }
            }
            if let ApiSource::Structural(api) = &api_source {
                capacity = capacity
                    .checked_add(k.key(*api)?.len())
                    .ok_or(TargetResourceReadErrorV1::Limit)?;
            }
            for binding in &options.structural.bindings {
                k.unit()?;
                capacity = capacity
                    .checked_add(k.key(&binding.declaration)?.len())
                    .ok_or(TargetResourceReadErrorV1::Limit)?;
            }
            capacity = capacity
                .checked_mul(2)
                .ok_or(TargetResourceReadErrorV1::Limit)?;
            k.admit_items(capacity as u64)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            let cleanup = Cleanup::new(capacity)?;
            let mut result = Draft::new(k.copy(options.binding)?, cleanup);
            let (types, projection) = result.parts();
            if let ApiSource::Structural(api) = &api_source {
                // Adopt after its complete recursive cleanup storage is owned.
                types.api = k.copy(*api)?;
            } else {
                types.api.schema = super::super::names::own_text("lwy.target-type-api", k)?;
            }
            types.rendered.origins = k.copy(&request.origins)?;
            types.rendered.origins.mappings.clear();
            projection.declarations = k.copy(&closure.declarations)?;
            projection.definitions = k.copy(&closure.definitions)?;
            projection.type_map = k.copy(&closure.type_map)?;
            projection.layouts = k.copy(&options.structural.layouts)?;
            Ok(result)
        },
        rejected,
    )
}
