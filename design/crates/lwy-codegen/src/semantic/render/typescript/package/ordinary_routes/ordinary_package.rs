//! Original source/bound callers join actual package bytes and retained role facts.
use super::super::super::{artifacts, operation_obligations, output_owner::OutputOwner};
use super::{binding_modules::BindingModule, bindings, ordinary};
use crate::semantic::render::typescript::package::assembly::{collect, module_imports};
use crate::semantic::render::typescript::package::core::{model::*, names};
use crate::semantic::render::typescript::package::operation_api::{
    planned_api, reference_names::ReferenceNames,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_binding_plan::*, target_resource::*,
};

pub(in crate::semantic::render::typescript) fn source(
    view: &PreparedTargetTypeViewV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<OutputOwner, SourceTypeRenderErrorV1> {
    let mut draft = ordinary::values(view, options, owner)?;
    finish(options, &mut draft, owner)?;
    let (types, projection) = draft.parts();
    OutputOwner::retain(types, projection, owner)
}

pub(in crate::semantic::render::typescript) fn bound<'f>(
    prepared: &PreparedTargetBindingV1<'_>,
    context: &TargetBindingPreContextV1<'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Emission<'f>, SourceTypeRenderErrorV1> {
    let selected = prepared.read_with_work(owner)?;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    let graph = names::for_binding(prepared, context.facts, context.structural, owner)?;
    let api = planned_api::values(
        selected.types,
        context.structural,
        &graph,
        super::super::super::native_members::NativeMemberInputs {
            request: context.request,
            view: selected.types,
            options: context.structural,
            support: &context.resource_inputs.support_types,
            types: context.facts.types,
            scalars: context.facts.scalars,
            builtins: context.facts.builtins,
        },
        owner,
    )?;
    let (mut draft, support_path) = ordinary::emit_named(
        selected.types,
        &options,
        api.read(),
        &graph,
        api.native(),
        owner,
    )?;
    let references = ReferenceNames::new(&graph, &context.resource_inputs.support_types, owner)?;
    let types = references.borrow(owner)?;
    let locations = bindings::modules(&selected.plan.instances, context.structural, owner)?;
    let mut prefixes = reserve(locations.len(), owner)?;
    for location in &locations {
        prefixes.push(module_imports::plan(
            context.structural,
            location.module,
            &location.path,
            &graph,
            references.support(),
            support_path.as_ref(),
            draft.types(),
            &draft
                .projection
                .as_ref()
                .expect("live projection")
                .symbol_bindings,
            owner,
        )?);
    }
    let mut imports = reserve(prefixes.len(), owner)?;
    for prefix in &prefixes {
        imports.push(prefix.tokens(owner)?);
    }
    let mut modules = reserve(locations.len(), owner)?;
    for (location, imports) in locations.iter().zip(&imports) {
        owner.unit()?;
        modules.push(BindingModule {
            module: location.module,
            path: &location.path,
            imports: Some(imports),
        });
    }
    let declarations = bindings::emit(
        prepared,
        context,
        &mut modules,
        &types,
        &module_imports::RUNTIME,
        &mut draft,
        owner,
    )?;
    for file in artifacts::binding_resources(prepared, owner)? {
        collect::append(&mut draft.parts().0.rendered.files, [file], 1, owner)?;
    }
    finish(&options, &mut draft, owner)?;
    let (types, projection) = draft.parts();
    let output = OutputOwner::retain(types, projection, owner)?;
    drop(draft);
    owner.poll()?;
    Ok(Emission {
        output,
        codec_runtime: None,
        codec_imports: vec![],
        bindings: declarations,
        factories: vec![],
        codec_functions: vec![],
    })
}

fn finish(
    options: &TargetTypeAssemblyOptionsV1<'_>,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    operation_obligations::check_api(
        owner.request(),
        &draft.types().api,
        &draft
            .projection
            .as_ref()
            .expect("live projection")
            .symbol_bindings,
        owner,
    )?;
    ordinary::finish(options, draft, owner)
}
