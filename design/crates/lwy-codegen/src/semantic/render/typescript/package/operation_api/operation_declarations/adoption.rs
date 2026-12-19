//! Join declaration bytes once, then place their actual flat span associations.
use super::*;
use crate::semantic::render::typescript::package::assembly::collect;
use crate::semantic::render::typescript::package::core::output::TypeDraft;

pub(in crate::semantic::render::typescript::package) fn adopt<'r>(
    mut batch: OperationDeclarations,
    output: &mut TypeDraft,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<SymbolBindingV1>, SourceTypeRenderErrorV1> {
    let placed = collect::append_header(output, batch.file, owner)?;
    for binding in &mut batch.bindings {
        owner.unit()?;
        binding.declaration_start = shifted(binding.declaration_start, placed.offset, owner)?;
        binding.declaration_end = shifted(binding.declaration_end, placed.offset, owner)?;
    }
    let request = owner.request();
    for mapping in &mut batch.mappings {
        owner.unit()?;
        mapping.generated.start = shifted(mapping.generated.start, placed.offset, owner)?;
        mapping.generated.end = shifted(mapping.generated.end, placed.offset, owner)?;
        mapping.artifact_content =
            owner.with_wire(request, |k| k.copy(&placed.content), rejected)?;
    }
    let count = batch.mappings.len();
    collect::append(
        &mut output.write().rendered.origins.mappings,
        batch.mappings,
        count,
        owner,
    )?;
    owner.poll()?;
    Ok(batch.bindings)
}

fn shifted<'r>(
    value: u64,
    offset: u64,
    owner: &mut impl EmissionWork<'r>,
) -> Result<u64, SourceTypeRenderErrorV1> {
    match value.checked_add(offset) {
        Some(value) => Ok(value),
        None => owner.reject(rejected(E::Limit)),
    }
}
