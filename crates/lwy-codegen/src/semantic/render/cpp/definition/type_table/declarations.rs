//! Actual graph declarations read back from the composed resource.
use super::*;
/// Each row comes from the actual writer IR and exact prepared artifact bytes.
pub struct CppTypeDeclarationsV1 {
    declarations: Vec<CppOperationDeclarationsV1>,
}
impl CppTypeDefinitionTableV1<'_> {
    /// Join every selected graph definition to its actual composed-artifact declaration.
    pub fn declarations_with_work_v1(
        &self,
        emission: &CppTargetEmissionV1<'_>,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppTypeDeclarationsV1, SourceTypeRenderErrorV1> {
        work.admit_items(self.definitions.len() as u64)?;
        let mut declarations = Vec::new();
        declarations
            .try_reserve_exact(self.definitions.len())
            .map_err(|_| allocation())?;
        for selected in &self.definitions {
            work.unit()?;
            declarations.push(match selected {
                Definition::Ordinary(selected) => {
                    selected.declarations_with_work_v1(emission, prepared, work)?
                }
                Definition::Code(selected) => {
                    selected.declarations_with_work_v1(emission, prepared, work)?
                }
            });
        }
        work.poll()?;
        Ok(CppTypeDeclarationsV1 { declarations })
    }
}
impl CppTypeDeclarationsV1 {
    /// Borrow the complete actual operation declaration table.
    pub fn declarations(&self) -> &[CppOperationDeclarationsV1] {
        &self.declarations
    }
    /// Compare actual rows with independent original selections and build inputs
    /// for private admission. This does not itself grant whole-target completion.
    pub fn emissions<'s>(
        &'s self,
        selected: &'s CppTypeDefinitionTableV1<'_>,
        roots: &'s CppValueRootSelectionV1<'_>,
        codes: Option<&'s CppCompiledCodeSelectionV1<'_>>,
        rows: &'s [Vec<GeneratedBodyRepresentationInputV1<'s>>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyEmissionV1<'s>>, SourceTypeRenderErrorV1> {
        if rows.len() != self.declarations.len() || rows.len() != selected.definitions.len() {
            return Err(missing());
        }
        // Validate even externally supplied rows before using them as actual adapters.
        selected.inputs(roots, codes, rows, work)?;
        work.admit_items(rows.len() as u64)?;
        let mut emissions = Vec::new();
        emissions
            .try_reserve_exact(rows.len())
            .map_err(|_| allocation())?;
        for ((actual, definition), row) in self
            .declarations
            .iter()
            .zip(&selected.definitions)
            .zip(rows)
        {
            work.unit()?;
            emissions.push(match definition {
                Definition::Ordinary(definition) => {
                    actual.emission(definition, roots, row, work)?
                }
                Definition::Code(definition) => {
                    definition.emission(actual, codes.ok_or_else(missing)?, row, work)?
                }
            });
        }
        work.poll()?;
        Ok(emissions)
    }
}
