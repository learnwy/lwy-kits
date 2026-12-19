//! Build the complete resource projection from genuine writer records and the original closure.
use crate::semantic::render::cpp::*;
use crate::semantic::{
    render_control::*, request::TypeEmissionRequest, target_resource::*,
    validate::RenderValidationContext,
};
mod links;

impl CppTargetEmissionV1<'_> {
    /// Provisional projection for A and later composed B. No Source or final
    /// executable admission is conferred by this structural DTO.
    pub fn projection_with_work_v1(
        &self,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &RenderValidationContext,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetResourceProjectionV1, SourceTypeRenderErrorV1> {
        self.check_package_with_work_v1(&options.structural.package, work)?;
        let request = work.request();
        let closure = target_definition_closure_from_assembly_with_work_v1(
            request,
            &self.types().api,
            options,
            validation,
            work,
        )?;
        self.project_closure_with_work_v1(request, &closure, options, work)
    }

    /// Project the actual API and retain its checked inputs for later stages of this attempt.
    pub fn projection_and_prepared_types_with_work_v1<'i>(
        &self,
        request: &'i TypeEmissionRequest,
        options: &TargetTypeAssemblyOptionsV1<'i>,
        validation: &'i RenderValidationContext,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(TargetResourceProjectionV1, PreparedTargetTypeInputsV1<'i>), SourceTypeRenderErrorV1>
    {
        self.check_package_with_work_v1(&options.structural.package, work)?;
        let prepared =
            PreparedTargetTypeInputsV1::prepare_with_work_v1(request, options, validation, work)?;
        let closure = prepared.definition_closure_for_api_with_work(&self.types().api, work)?;
        let projection = self.project_closure_with_work_v1(request, closure, options, work)?;
        Ok((projection, prepared))
    }

    /// Capture checked projection metadata for independent admission of A and composed B.
    pub fn retained_projection_and_prepared_types_with_work_v1<'i>(
        &self,
        request: &'i TypeEmissionRequest,
        options: &TargetTypeAssemblyOptionsV1<'i>,
        validation: &'i RenderValidationContext,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(PreparedTargetProjectionV1, PreparedTargetTypeInputsV1<'i>), SourceTypeRenderErrorV1>
    {
        self.check_package_with_work_v1(&options.structural.package, work)?;
        let mut prepared =
            PreparedTargetTypeInputsV1::prepare_with_work_v1(request, options, validation, work)?;
        let closure = prepared.definition_closure_for_api_with_work(&self.types().api, work)?;
        let range = work.range_inputs()?;
        let parts = work.with_wire(
            request,
            |k| {
                let (operation_links, symbol_bindings) = self.projection_links(closure, k)?;
                let (codec_projections, range_bindings) = match range {
                    Some(range) => (copy_slice(range.codecs, k)?, copy_slice(range.bindings, k)?),
                    None => (vec![], vec![]),
                };
                Ok(PreparedProjectionParts {
                    operation_links,
                    symbol_bindings,
                    codec_projections,
                    range_bindings,
                })
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )?;
        let projection = prepared.capture_projection_with_work(parts, work)?;
        Ok((projection, prepared))
    }

    fn project_closure_with_work_v1(
        &self,
        request: &TypeEmissionRequest,
        closure: &TargetDefinitionClosureV1,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetResourceProjectionV1, SourceTypeRenderErrorV1> {
        let range = work.range_inputs()?;
        work.with_wire(
            request,
            |k| {
                let (links, spans) = self.projection_links(closure, k)?;
                Ok(TargetResourceProjectionV1 {
                    binding: k.copy(options.binding)?,
                    declarations: k.copy(&closure.declarations)?,
                    definitions: k.copy(&closure.definitions)?,
                    type_map: k.copy(&closure.type_map)?,
                    layouts: k.copy(&options.structural.layouts)?,
                    operation_links: links,
                    symbol_bindings: spans,
                    helper_imports: vec![],
                    codec_projections: match range.as_ref() {
                        Some(range) => copy_slice(range.codecs, k)?,
                        None => vec![],
                    },
                    range_bindings: match range.as_ref() {
                        Some(range) => copy_slice(range.bindings, k)?,
                        None => vec![],
                    },
                    range_companion: None,
                })
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )
    }
}

fn copy_slice<T: crate::semantic::target_resource::wire::closed_wire::Wire>(
    values: &[T],
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<Vec<T>, TargetResourceReadErrorV1> {
    k.admit_items(values.len() as u64)?;
    let mut out = Vec::new();
    out.try_reserve_exact(values.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    for value in values {
        out.push(k.copy(value)?);
    }
    Ok(out)
}
