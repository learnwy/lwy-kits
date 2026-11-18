//! Independent Code operation definitions and actual declaration joins.
use super::*;
/// Independent compiled-Code operation selection before emitted declarations exist.
pub struct CppCompiledCodeDefinitionV1<'a> {
    base: crate::semantic::render::cpp::CppOperationDefinitionV1<'a>,
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Select a genuine compiled-Code definition from the original operation plan.
    pub fn select_code_definition_with_work_v1<'s>(
        &'s self,
        operation: CppRequiredOperationV1<'s>,
        codes: &CppCompiledCodeSelectionV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppCompiledCodeDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        codes.binding(&operation, work)?;
        Ok(CppCompiledCodeDefinitionV1 {
            base: self.select_operation_with_work_v1(operation, work)?,
        })
    }
}
impl CppCompiledCodeDefinitionV1<'_> {
    /// Original operation and physical calling convention.
    pub fn operation(&self) -> &CppRequiredOperationV1<'_> {
        self.base.operation()
    }
    /// Build the selected Code definition with its checked SDK adapter.
    pub fn definition<'s>(
        &'s self,
        codes: &'s CppCompiledCodeSelectionV1<'_>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        self.base.definition_using(
            codes.adapter(self.base.operation(), representations, work)?,
            work,
        )
    }
    /// Join the selected definition to actual composed-artifact declarations.
    pub fn declarations_with_work_v1(
        &self,
        emission: &crate::semantic::render::cpp::CppTargetEmissionV1<'_>,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<crate::semantic::render::cpp::CppOperationDeclarationsV1, SourceTypeRenderErrorV1>
    {
        self.base
            .declarations_with_work_v1(emission, prepared, work)
    }
    /// Build actual Code emission evidence from the retained writer declarations.
    pub fn emission<'s>(
        &'s self,
        actual: &'s crate::semantic::render::cpp::CppOperationDeclarationsV1,
        codes: &'s CppCompiledCodeSelectionV1<'_>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyEmissionV1<'s>, SourceTypeRenderErrorV1> {
        self.definition(codes, representations, work)?;
        let operation = actual.actual_operation();
        if actual.actual_port() != CppValuePortV1::CompiledCode {
            return work.reject(wire_error(TargetResourceReadErrorV1::HelperMismatch));
        }
        let mut selected = None;
        for binding in &codes.bindings {
            work.unit()?;
            if binding.ty == operation.type_id {
                selected = Some(&binding.binding);
                break;
            }
        }
        let binding = selected.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(wire_error(
                TargetResourceReadErrorV1::MissingReference,
            ))
        })?;
        let wrapper = GeneratedBodyAdapterInputV1 {
            binding,
            signature: GeneratedBodySignatureV1::TypeOperation(&operation.signature),
            representations,
        };
        actual.emission_using(&self.base, wrapper, work)
    }
}
