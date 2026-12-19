//! Original C++ operation selection exists before any candidate bytes or spans.
use super::{driver::wire_error, emission_ir::*};
use crate::semantic::render::cpp::{graph::graph_model::OperationBody, writing::graph_emission};
use crate::semantic::{
    render_control::*, request::*, target_resource::*, target_types::*,
    validate::RenderValidationContext,
};
/// Checked original graph and explicit package options, without emitted code.
pub struct PreparedCppLibraryV1<'a, 'o> {
    request: &'a TypeEmissionRequest,
    options: &'o TargetRenderOptionsV1,
    plan: graph_emission::Plan,
}
/// Independently selected logical and physical operation ABI before emission.
#[derive(Clone, Copy)]
pub struct CppRequiredOperationV1<'a> {
    pub(in crate::semantic::render::cpp) request: &'a TypeEmissionRequest,
    pub(in crate::semantic::render::cpp) plan: &'a graph_emission::Plan,
    /// Original graph owner's provenance, selected before emitted bytes.
    pub(in crate::semantic::render::cpp) origin: crate::semantic::graph::OriginId,
    pub(in crate::semantic::render::cpp) operation: &'a TypeOperationV1,
    pub(in crate::semantic::render::cpp) arguments: CppArgumentsV1,
    pub(in crate::semantic::render::cpp) result: CppResultV1,
    pub(in crate::semantic::render::cpp) port:
        crate::semantic::render::cpp::graph::ports::CppValuePortV1,
}
impl CppRequiredOperationV1<'_> {
    /// Selected public SDK or compiled-code port.
    pub fn port(&self) -> crate::semantic::render::cpp::graph::ports::CppValuePortV1 {
        self.port
    }
    /// Original logical graph operation and its complete signature.
    pub fn operation(&self) -> &TypeOperationV1 {
        self.operation
    }
    /// Original graph provenance selected before emission.
    pub fn origin(&self) -> crate::semantic::graph::OriginId {
        self.origin
    }
    /// Selected physical argument convention.
    pub fn arguments(&self) -> CppArgumentsV1 {
        self.arguments
    }
    /// Selected physical result envelope.
    pub fn result(&self) -> CppResultV1 {
        self.result
    }
}
/// A public family factory selected from the original graph, before its body/span.
pub struct CppRequiredFamilyFactoryV1 {
    /// Ordered target namespace and owning type tokens.
    pub module: &'static [&'static str],
    /// Factory member identifier.
    pub name: &'static str,
    /// Confined artifact path selected before emission.
    pub artifact: &'static str,
    /// Original provenance required for the emitted factory.
    pub origin: crate::semantic::graph::OriginId,
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Iterate every independently selected graph operation.
    pub fn operations(&self) -> impl ExactSizeIterator<Item = CppRequiredOperationV1<'_>> {
        self.plan
            .operations
            .iter()
            .map(|op| CppRequiredOperationV1 {
                request: self.request,
                plan: &self.plan,
                port: crate::semantic::render::cpp::graph::ports::planned(op),
                origin: self.request.graph.nodes[op.owner].origin,
                operation: &op.api,
                arguments: op.physical,
                result: match op.body {
                    OperationBody::Release => CppResultV1::Release,
                    OperationBody::Compare => CppResultV1::OrderCall,
                    OperationBody::CodeCall => CppResultV1::SourceCall,
                    _ => CppResultV1::ValueCall,
                },
            })
    }
    pub(in crate::semantic::render::cpp) fn owns(
        &self,
        operation: &CppRequiredOperationV1<'_>,
    ) -> bool {
        std::ptr::eq(&self.plan, operation.plan)
    }
    /// Original independently selected physical package, never inferred from output.
    pub fn package(&self) -> &TargetPackagePlanV1 {
        &self.options.package
    }
    /// Select the declare and bind_registered family factories, when an origin exists.
    pub fn family_factories(&self) -> Option<[CppRequiredFamilyFactoryV1; 2]> {
        let origin = self.plan.factory_origin?;
        Some(
            ["declare", "bind_registered"].map(|name| CppRequiredFamilyFactoryV1 {
                module: &["lwy_generated", "Types"],
                name,
                artifact: "include/lwy-generated/types.hpp",
                origin,
            }),
        )
    }
}
impl<'a> PreparedCppLibraryV1<'a, '_> {
    pub(in crate::semantic::render::cpp) fn original_request(&self) -> &'a TypeEmissionRequest {
        self.request
    }
    /// Emit actual methods from the already selected original operation plan.
    pub fn emit_with_work_v1(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppTargetEmissionV1<'a>, SourceTypeRenderErrorV1> {
        let output = work.with_wire(
            self.request,
            |k| graph_emission::emit_planned(self.request, self.options, &self.plan, k),
            wire_error,
        )?;
        let storage = super::storage::declarations(self.request, work)?;
        let package =
            work.with_wire(self.request, |k| k.copy(&self.options.package), wire_error)?;
        work.poll()?;
        Ok(CppTargetEmissionV1::new(
            self.request,
            output,
            storage,
            self.options.package.symbol_limit,
            package,
        ))
    }
}
/// Validate the original graph/package and choose the full C++ operation closure.
/// Required keys/signatures/ownership/physical ports do not come from a candidate.
pub fn prepare_cpp_library_with_work_v1<'a, 'o>(
    request: &'a TypeEmissionRequest,
    options: &'o TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedCppLibraryV1<'a, 'o>, SourceTypeRenderErrorV1> {
    let plan =
        prepare_structural_target_type_view_with_work_v1(request, options, validation, work)?
            .with_checked_graph(
                |graph, k| graph_emission::plan(graph.request(), options, k).map_err(wire_error),
                |e| e,
            )?;
    work.poll()?;
    Ok(PreparedCppLibraryV1 {
        request,
        options,
        plan,
    })
}
