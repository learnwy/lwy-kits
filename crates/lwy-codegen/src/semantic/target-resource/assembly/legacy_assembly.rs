//! Legacy publication consumes the retained assembly without new work or identity.
use super::super::{
    wire::{Cleanup, Wire},
    *,
};
use super::RetainedAssembly;
use crate::semantic::{symbol::RenderedTypes, target_types::TargetTypesV1};
use TargetResourceReadErrorV1 as E;
pub(in crate::semantic::target_resource) fn publish(
    retained: RetainedAssembly,
) -> Result<SourceTargetTypesV1, E> {
    let RetainedAssembly {
        files,
        mut resource,
        codec_runtime: _,
        owned: _,
    } = retained;
    let data = resource.data.take().ok_or(E::Encoding)?;
    let TargetTypeResourceV1 {
        schema,
        major: _,
        minor: _,
        binding,
        request,
        declarations,
        definitions,
        type_map,
        api,
        layouts,
        type_symbols,
        alias_symbols,
        operation_links,
        symbol_bindings,
        helper_imports,
        helper_requirements,
        codec_projections,
        range_bindings,
        range_companion,
        artifacts,
        origins,
    } = data;
    // All remaining provisional metadata drains with the reserve already owned
    // by the reader. No polling, helper invocation or new allocation occurs here.
    schema.discard(&mut resource.cleanup);
    request.discard(&mut resource.cleanup);
    declarations.discard(&mut resource.cleanup);
    definitions.discard(&mut resource.cleanup);
    type_map.discard(&mut resource.cleanup);
    layouts.discard(&mut resource.cleanup);
    operation_links.discard(&mut resource.cleanup);
    symbol_bindings.discard(&mut resource.cleanup);
    helper_imports.discard(&mut resource.cleanup);
    codec_projections.discard(&mut resource.cleanup);
    range_bindings.discard(&mut resource.cleanup);
    range_companion.discard(&mut resource.cleanup);
    artifacts.discard(&mut resource.cleanup);
    let cleanup = std::mem::replace(&mut resource.cleanup, Cleanup::empty());
    Ok(SourceTargetTypesV1 {
        types: Some(TargetTypesV1 {
            rendered: RenderedTypes {
                files,
                symbols: type_symbols,
                alias_symbols,
                helper_requirements,
                origins,
            },
            api,
        }),
        binding,
        cleanup,
        terminal: std::cell::Cell::new(None),
    })
}
