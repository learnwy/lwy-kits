//! Real generated package composition precedes retained assembly and publication.
use super::super::{artifacts, codecs, names, output_owner::OutputOwner, representation};
use super::{
    associations, collect, factories, fragments, imports, index, model::*, operations, prepare,
    requirements,
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetTypeAssemblyOptionsV1},
};

pub(in crate::semantic::render::typescript) fn generated<'a>(
    prepared: &PreparedTargetBindingV1<'_>,
    context: &TargetBindingPreContextV1<'a>,
    body: &'a GeneratedBodyPreInputsV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Emission<'a>, SourceTypeRenderErrorV1> {
    let selected = prepared.read_with_work(owner)?;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    let mut draft = prepare::draft(selected.types, &options, body, owner)?;
    let native = operations::generated(
        body,
        context.structural,
        &mut draft,
        super::super::native_members::NativeMemberInputs {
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
    draft.parts().1.codec_projections = codecs::projections(selected.types, owner)?;
    imports::helper_imports(
        context.structural,
        context.resource_inputs,
        &mut draft,
        owner,
    )?;
    requirements::emit(context.structural, &mut draft, owner)?;
    let graph_names = names::graph_names(prepared, context.facts, owner)?;
    let ir = representation::type_ir(selected.types, owner)?;
    let factories = factories::emit(
        prepared,
        context,
        body,
        &ir,
        &graph_names,
        &native,
        &mut draft,
        owner,
    )?;
    associations::generated(&factories, &mut draft, owner)?;
    associations::operation_links(&mut draft, owner)?;
    for file in artifacts::binding_resources(prepared, owner)? {
        collect::append(&mut draft.parts().0.rendered.files, [file], 1, owner)?;
    }
    let origin = body.factories[0].origin;
    index::emit(body, context.structural, &mut draft, owner)?;
    fragments::emit(context.structural, &mut draft, origin, owner)?;
    let (types, projection) = draft.parts();
    let output = OutputOwner::retain(types, projection, owner)?;
    drop(draft);
    owner.poll()?;
    Ok(Emission {
        output,
        bindings: vec![],
        factories,
    })
}
