//! Typed ordinary admission rows and their deduplicated approved closure.
use crate::semantic::render::cpp::*;
use crate::semantic::target_resource::wire::closed_wire::Kernel;
use crate::semantic::{render_control::*, target_binding_plan::*, target_resource::*};
/// Independent graph and binding requirements with their deduplicated adapter closure.
pub struct CppOperationInputsV1<'a> {
    request: &'a crate::semantic::request::TypeEmissionRequest,
    helpers: Vec<GeneratedBodyAdapterInputV1<'a>>,
    definitions: Vec<GeneratedBodyDefinitionV1<'a>>,
    wrappers: Vec<GeneratedBodyAdapterInputV1<'a>>,
    representations: Vec<GeneratedBodyRepresentationInputV1<'a>>,
}
impl<'a> CppOperationInputsV1<'a> {
    /// Complete independently selected generated-body definitions.
    pub fn definitions(&self) -> &[GeneratedBodyDefinitionV1<'a>] {
        &self.definitions
    }
    /// Deduplicated public wrapper adapters selected by these definitions.
    pub fn wrappers(&self) -> &[GeneratedBodyAdapterInputV1<'a>] {
        &self.wrappers
    }
    /// Deduplicated helper adapters selected by these definitions.
    pub fn helpers(&self) -> &[GeneratedBodyAdapterInputV1<'a>] {
        &self.helpers
    }
    /// Join independently selected canonical Binding rows into the graph table.
    /// This is finite input assembly; the original shared pre-validator and
    /// whole-target private finalizer must still admit every row and control.
    pub fn with_bindings(
        mut self,
        bindings: &[GeneratedBodyDefinitionV1<'a>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(crate::semantic::render::cpp::pipeline::driver::wire_error(
                TargetResourceReadErrorV1::RequestMismatch,
            ));
        }
        for definition in bindings {
            work.unit()?;
            if !matches!(definition.entry, GeneratedBodyEntryV1::Binding { .. })
                || !matches!(definition.signature, GeneratedBodySignatureV1::Binding(_))
            {
                return work.reject(crate::semantic::render::cpp::pipeline::driver::wire_error(
                    TargetResourceReadErrorV1::HelperMismatch,
                ));
            }
        }
        work.admit_items(bindings.len() as u64)?;
        if bindings.len() > self.definitions.capacity() - self.definitions.len() {
            work.admit_items(self.definitions.len() as u64)?;
        }
        self.definitions
            .try_reserve(bindings.len())
            .map_err(|_| rejected())?;
        self.definitions.extend_from_slice(bindings);
        assemble_inputs(self.request, self.definitions, work)
    }
    /// Deduplicated physical value representations required by the selected adapters.
    pub fn representations(&self) -> &[GeneratedBodyRepresentationInputV1<'a>] {
        &self.representations
    }
}
fn rejected() -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(crate::semantic::render::cpp::pipeline::driver::wire_error(
        TargetResourceReadErrorV1::Limit,
    ))
}
pub(in crate::semantic::render::cpp) fn same_rep(
    a: GeneratedBodyRepresentationInputV1<'_>,
    b: GeneratedBodyRepresentationInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, TargetResourceReadErrorV1> {
    let same = match (a.value, b.value) {
        (GeneratedBodyValueV1::TypeParameter(a), GeneratedBodyValueV1::TypeParameter(b)) => {
            k.equal(a, b)?
        }
        (
            GeneratedBodyValueV1::TypeReturn {
                r#type: a,
                ownership: x,
            },
            GeneratedBodyValueV1::TypeReturn {
                r#type: b,
                ownership: y,
            },
        ) => x == y && k.equal(a, b)?,
        (GeneratedBodyValueV1::BindingParameter(a), GeneratedBodyValueV1::BindingParameter(b)) => {
            k.equal(a, b)?
        }
        (GeneratedBodyValueV1::BindingReturn(a), GeneratedBodyValueV1::BindingReturn(b)) => {
            k.equal(a, b)?
        }
        _ => false,
    };
    Ok(same && k.equal(a.revision, b.revision)? && k.equal(a.binding, b.binding)?)
}
fn same_adapter(
    a: GeneratedBodyAdapterInputV1<'_>,
    b: GeneratedBodyAdapterInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, TargetResourceReadErrorV1> {
    let same_signature = match (a.signature, b.signature) {
        (
            GeneratedBodySignatureV1::TypeOperation(a),
            GeneratedBodySignatureV1::TypeOperation(b),
        ) => k.equal(a, b)?,
        (GeneratedBodySignatureV1::Binding(a), GeneratedBodySignatureV1::Binding(b)) => {
            k.equal(a, b)?
        }
        _ => false,
    };
    if a.representations.len() != b.representations.len()
        || !same_signature
        || !k.equal(a.binding, b.binding)?
    {
        return Ok(false);
    }
    for (left, right) in a.representations.iter().zip(b.representations) {
        k.unit()?;
        if !same_rep(*left, *right, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn approve<'a>(
    adapter: GeneratedBodyAdapterInputV1<'a>,
    approved: &mut Vec<GeneratedBodyAdapterInputV1<'a>>,
    representations: &mut Vec<GeneratedBodyRepresentationInputV1<'a>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), TargetResourceReadErrorV1> {
    for representation in adapter.representations {
        let mut found = false;
        for prior in representations.iter() {
            k.unit()?;
            if same_rep(*representation, *prior, k)? {
                found = true;
                break;
            }
        }
        if !found {
            k.admit_items(1)?;
            if representations.len() == representations.capacity() {
                k.admit_items(representations.len() as u64)?;
            }
            representations
                .try_reserve(1)
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            representations.push(*representation);
        }
    }
    for prior in approved.iter() {
        k.unit()?;
        if same_adapter(adapter, *prior, k)? {
            return Ok(());
        }
    }
    k.admit_items(1)?;
    if approved.len() == approved.capacity() {
        k.admit_items(approved.len() as u64)?;
    }
    approved
        .try_reserve(1)
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    approved.push(adapter);
    Ok(())
}
/// Shared closure over ordinary, compiled-Code and original native Binding rows.
/// Expected source selections and actual emissions remain independent inputs.
pub(in crate::semantic::render::cpp) fn assemble_inputs<'a>(
    request: &'a crate::semantic::request::TypeEmissionRequest,
    definitions: Vec<GeneratedBodyDefinitionV1<'a>>,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CppOperationInputsV1<'a>, SourceTypeRenderErrorV1> {
    let mut wrappers = Vec::new();
    let mut helpers = Vec::new();
    let mut representations = Vec::new();
    work.with_wire(
        request,
        |k| {
            for definition in &definitions {
                k.unit()?;
                approve(definition.wrapper, &mut wrappers, &mut representations, k)?;
                for helper in definition.helpers {
                    k.unit()?;
                    approve(*helper, &mut helpers, &mut representations, k)?;
                }
            }
            Ok(())
        },
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )?;
    work.poll()?;
    Ok(CppOperationInputsV1 {
        request,
        definitions,
        wrappers,
        helpers,
        representations,
    })
}
/// Compatibility name for callers selecting only ordinary operations.
pub type CppOrdinaryInputsV1<'a> = CppOperationInputsV1<'a>;
impl CppOrdinaryDefinitionTableV1<'_> {
    /// Complete ordinary rows only; Code and native binding obligations remain separate.
    pub fn inputs<'s>(
        &'s self,
        ports: &'s CppValueRootSelectionV1<'_>,
        rows: &'s [Vec<GeneratedBodyRepresentationInputV1<'s>>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOrdinaryInputsV1<'s>, SourceTypeRenderErrorV1> {
        if rows.len() != self.definitions().len() {
            return work.reject(crate::semantic::render::cpp::pipeline::driver::wire_error(
                TargetResourceReadErrorV1::MissingReference,
            ));
        }
        let mut definitions = Vec::new();
        work.admit_items(rows.len() as u64)?;
        definitions
            .try_reserve_exact(rows.len())
            .map_err(|_| rejected())?;
        for (selected, row) in self.definitions().iter().zip(rows) {
            let expected = ports.ordinary_representations(selected.operation(), work)?;
            check_representations(self.original_request(), row, &expected, work)?;
            definitions.push(selected.definition(ports, row, work)?);
        }
        assemble_inputs(self.original_request(), definitions, work)
    }
}
pub(in crate::semantic::render::cpp) fn check_representations(
    request: &crate::semantic::request::TypeEmissionRequest,
    actual: &[GeneratedBodyRepresentationInputV1<'_>],
    expected: &[GeneratedBodyRepresentationInputV1<'_>],
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    work.with_wire(
        request,
        |k| {
            if actual.len() != expected.len() {
                return Err(TargetResourceReadErrorV1::HelperMismatch);
            }
            for (a, b) in actual.iter().zip(expected) {
                k.unit()?;
                if !same_rep(*a, *b, k)? {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
            }
            Ok(())
        },
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )
}
