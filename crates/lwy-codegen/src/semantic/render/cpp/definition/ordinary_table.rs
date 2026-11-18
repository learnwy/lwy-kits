//! Whole ordinary-operation selection from the original library, before emission.
use crate::semantic::render::cpp::*;
use crate::semantic::{render_control::*, target_resource::*};
/// Original ordinary operation definitions selected before candidate bytes.
pub struct CppOrdinaryDefinitionTableV1<'a> {
    request: &'a crate::semantic::request::TypeEmissionRequest,
    definitions: Vec<CppOrdinaryDefinitionV1<'a>>,
    code: Vec<CppRequiredOperationV1<'a>>,
}
impl CppOrdinaryDefinitionTableV1<'_> {
    pub(in crate::semantic::render::cpp) fn original_request(
        &self,
    ) -> &crate::semantic::request::TypeEmissionRequest {
        self.request
    }
    /// Borrow the complete independently selected ordinary definition table.
    pub fn definitions(&self) -> &[CppOrdinaryDefinitionV1<'_>] {
        &self.definitions
    }
    /// Original Code obligations remain explicit and require their own control producer.
    pub fn compiled_code(&self) -> &[CppRequiredOperationV1<'_>] {
        &self.code
    }
    /// Select each definition's original physical representation rows.
    pub fn representations<'s>(
        &'s self,
        ports: &'s CppValueRootSelectionV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<
        Vec<Vec<crate::semantic::target_binding_plan::GeneratedBodyRepresentationInputV1<'s>>>,
        SourceTypeRenderErrorV1,
    > {
        work.admit_items(self.definitions.len() as u64)?;
        let mut rows = Vec::new();
        rows.try_reserve_exact(self.definitions.len())
            .map_err(|_| {
                SourceTypeRenderErrorV1::Rejected(
                    crate::semantic::render::cpp::pipeline::driver::wire_error(
                        TargetResourceReadErrorV1::Limit,
                    ),
                )
            })?;
        for definition in &self.definitions {
            rows.push(ports.ordinary_representations(definition.operation(), work)?);
        }
        Ok(rows)
    }
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Select every ordinary graph operation through the original library plan.
    pub fn select_ordinary_table_with_work_v1<'s>(
        &'s self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOrdinaryDefinitionTableV1<'s>, SourceTypeRenderErrorV1> {
        let mut code_count = 0usize;
        let mut ordinary_count = 0usize;
        for operation in self.operations() {
            work.unit()?;
            if operation.port() == CppValuePortV1::CompiledCode {
                code_count += 1;
            } else {
                ordinary_count += 1;
            }
        }
        work.admit_items(self.operations().len() as u64)?;
        let mut definitions = Vec::new();
        let mut code = Vec::new();
        definitions.try_reserve_exact(ordinary_count).map_err(|_| {
            SourceTypeRenderErrorV1::Rejected(
                crate::semantic::render::cpp::pipeline::driver::wire_error(
                    TargetResourceReadErrorV1::Limit,
                ),
            )
        })?;
        code.try_reserve_exact(code_count).map_err(|_| {
            SourceTypeRenderErrorV1::Rejected(
                crate::semantic::render::cpp::pipeline::driver::wire_error(
                    TargetResourceReadErrorV1::Limit,
                ),
            )
        })?;
        for operation in self.operations() {
            if operation.port() == CppValuePortV1::CompiledCode {
                code.push(operation);
            } else {
                definitions.push(self.select_ordinary_with_work_v1(operation, work)?);
            }
        }
        work.poll()?;
        Ok(CppOrdinaryDefinitionTableV1 {
            request: self.original_request(),
            definitions,
            code,
        })
    }
}
