//! Resource-backed ordinary staging adopts a real operation API before package assembly.
#[cfg(test)]
mod tests;
use super::super::super::{codecs, representation};
use crate::semantic::render::typescript::package::assembly::{
    collect, fragments, imports, requirements,
};
use crate::semantic::render::typescript::package::core::{model::*, names, prepare};
use crate::semantic::render::typescript::package::factory::associations;
use crate::semantic::render::typescript::package::library::support_modules;
use crate::semantic::render::typescript::package::operation_api::{
    operation_modules, planned_api, reference_names::ReferenceNames,
};
use crate::semantic::render::typescript::package::type_declarations::type_modules;

/// Private direct-construction stage, pending the other ordinary capabilities.
pub(in crate::semantic::render::typescript::package) fn constructors(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    let graph = names::graph_names(owner.request(), options.structural, owner)?;
    let api = planned_api::constructors(view, options.structural, &graph, owner)?;
    emit(view, options, api.read(), owner)
}

/// Product stage; final public assembly still requires every other capability.
pub(in crate::semantic::render::typescript::package) fn products(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    let graph = names::graph_names(owner.request(), options.structural, owner)?;
    let api = planned_api::products(view, options.structural, &graph, owner)?;
    emit(view, options, api.read(), owner)
}

pub(in crate::semantic::render::typescript::package) fn values(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    let graph = names::graph_names(owner.request(), options.structural, owner)?;
    let api = planned_api::values(
        view,
        options.structural,
        &graph,
        super::super::super::native_members::NativeMemberInputs {
            request: owner.request(),
            view,
            options: options.structural,
            support: &options.resource_inputs.support_types,
            types: &[],
            scalars: &[],
            builtins: &[],
        },
        owner,
    )?;
    emit_named(view, options, api.read(), &graph, api.native(), owner).map(|(draft, _)| draft)
}
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetTypeAssemblyOptionsV1},
    target_types::TargetTypeApiV1,
};

/// S4–S6 package staging only. The private caller must derive the API from its
/// real operation plan, finish bindings/layout/Range artifacts, then use the
/// existing checked assembly/publication path. This accepts no Source authority.
pub(in crate::semantic::render::typescript::package) fn emit(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    api: &TargetTypeApiV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Draft, SourceTypeRenderErrorV1> {
    let graph = names::graph_names(owner.request(), options.structural, owner)?;
    emit_named(view, options, api, &graph, &[], owner).map(|(draft, _)| draft)
}

/// Bound callers supply the real common source-name association exactly once.
pub(in crate::semantic::render::typescript::package) fn emit_named(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    api: &TargetTypeApiV1,
    graph: &[super::super::super::names::GraphName],
    native: &[super::super::super::native_members::NativeMemberPlan<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(Draft, Option<String>), SourceTypeRenderErrorV1> {
    let request = owner.request();
    let mut draft = prepare::structural(view, options, api, owner)?;
    let ir = representation::type_ir(view, owner)?;
    let bindings = type_modules::emit(
        request,
        options.structural,
        &ir,
        graph,
        &mut draft.output,
        owner,
    )?;
    let count = bindings.len();
    collect::append(&mut draft.parts().1.symbol_bindings, bindings, count, owner)?;
    let references = ReferenceNames::new(graph, &options.resource_inputs.support_types, owner)?;
    let mut types = references.borrow(owner)?;
    super::super::super::native_members::hash_names(native, &mut types, owner)?;
    let support_path = support_modules::emit(
        options.structural,
        graph,
        &options.resource_inputs.support_types,
        &types,
        native,
        &mut draft.output,
        owner,
    )?;
    operation_modules::emit(
        options.structural,
        graph,
        &types,
        references.support(),
        support_path.as_ref(),
        &mut draft,
        owner,
    )?;
    draft.parts().1.codec_projections = codecs::projections(view, owner)?;
    imports::helper_imports(
        options.structural,
        options.resource_inputs,
        &mut draft,
        owner,
    )?;
    requirements::emit(options.structural, &mut draft, owner)?;
    owner.poll()?;
    Ok((draft, support_path))
}

/// Run only after every ordinary/binding/layout declaration and Range artifact
/// has been adopted: links use the final sorted symbol table and exports name
/// the actual final module set.
pub(in crate::semantic::render::typescript::package) fn finish(
    options: &TargetTypeAssemblyOptionsV1<'_>,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    associations::operation_links(draft, owner)?;
    fragments::emit_types(options.structural, &mut draft.output, None, owner)?;
    owner.poll()
}
