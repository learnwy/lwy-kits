//! Every original graph operation, selected before bytes and joined after composition.
use crate::semantic::render::cpp::*;
use crate::semantic::{render_control::*, target_binding_plan::*, target_resource::*};
mod declarations;
pub use declarations::CppTypeDeclarationsV1;

enum Definition<'a> {
    Ordinary(CppOperationDefinitionV1<'a>),
    Code(CppCompiledCodeDefinitionV1<'a>),
}
/// Graph-operation scope only. Original native Binding definitions and controls
/// remain mandatory inputs to the whole-target private finalizer.
pub struct CppTypeDefinitionTableV1<'a> {
    request: &'a crate::semantic::request::TypeEmissionRequest,
    definitions: Vec<Definition<'a>>,
}
fn missing() -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(crate::semantic::render::cpp::pipeline::driver::wire_error(
        TargetResourceReadErrorV1::MissingReference,
    ))
}
fn allocation() -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(crate::semantic::render::cpp::pipeline::driver::wire_error(
        TargetResourceReadErrorV1::Limit,
    ))
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Select the whole original operation plan; absent Code ports reject any Code row.
    pub fn select_type_table_with_work_v1<'s>(
        &'s self,
        codes: Option<&CppCompiledCodeSelectionV1<'_>>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppTypeDefinitionTableV1<'s>, SourceTypeRenderErrorV1> {
        work.admit_items(self.operations().len() as u64)?;
        let mut definitions = Vec::new();
        definitions
            .try_reserve_exact(self.operations().len())
            .map_err(|_| allocation())?;
        for operation in self.operations() {
            work.unit()?;
            definitions.push(if operation.port() == CppValuePortV1::CompiledCode {
                Definition::Code(self.select_code_definition_with_work_v1(
                    operation,
                    codes.ok_or_else(missing)?,
                    work,
                )?)
            } else {
                Definition::Ordinary(self.select_ordinary_with_work_v1(operation, work)?)
            });
        }
        work.poll()?;
        Ok(CppTypeDefinitionTableV1 {
            request: self.original_request(),
            definitions,
        })
    }
}
impl CppTypeDefinitionTableV1<'_> {
    /// Select physical representation rows for all ordinary and compiled-Code definitions.
    pub fn representations<'s>(
        &'s self,
        roots: &'s CppValueRootSelectionV1<'_>,
        codes: Option<&'s CppCompiledCodeSelectionV1<'_>>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<Vec<GeneratedBodyRepresentationInputV1<'s>>>, SourceTypeRenderErrorV1> {
        work.admit_items(self.definitions.len() as u64)?;
        let mut rows = Vec::new();
        rows.try_reserve_exact(self.definitions.len())
            .map_err(|_| allocation())?;
        for definition in &self.definitions {
            work.unit()?;
            rows.push(match definition {
                Definition::Ordinary(selected) => {
                    roots.ordinary_representations(selected.operation(), work)?
                }
                Definition::Code(selected) => {
                    codes
                        .ok_or_else(missing)?
                        .representations(selected.operation(), roots, work)?
                }
            });
        }
        Ok(rows)
    }
    /// Verify all rows from the original selections, then deduplicate approved
    /// adapters and representations across both physical operation families.
    pub fn inputs<'s>(
        &'s self,
        roots: &'s CppValueRootSelectionV1<'_>,
        codes: Option<&'s CppCompiledCodeSelectionV1<'_>>,
        rows: &'s [Vec<GeneratedBodyRepresentationInputV1<'s>>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOperationInputsV1<'s>, SourceTypeRenderErrorV1> {
        if rows.len() != self.definitions.len() {
            return Err(missing());
        }
        let expected = self.representations(roots, codes, work)?;
        work.admit_items(rows.len() as u64)?;
        let mut definitions = Vec::new();
        definitions
            .try_reserve_exact(rows.len())
            .map_err(|_| allocation())?;
        for ((selected, row), expected) in self.definitions.iter().zip(rows).zip(&expected) {
            crate::semantic::render::cpp::definition::ordinary_inputs::check_representations(
                self.request,
                row,
                expected,
                work,
            )?;
            definitions.push(match selected {
                Definition::Ordinary(selected) => selected.definition(roots, row, work)?,
                Definition::Code(selected) => {
                    selected.definition(codes.ok_or_else(missing)?, row, work)?
                }
            });
        }
        crate::semantic::render::cpp::definition::ordinary_inputs::assemble_inputs(
            self.request,
            definitions,
            work,
        )
    }
}
