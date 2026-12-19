//! All provisional recursive metadata owns a pre-admitted iterative cleanup reserve.
use super::super::super::{generated_completion::FactoryEmission, output_owner::OutputOwner};
#[cfg(test)]
use crate::semantic::render::typescript::batch::binding_batch::BindingDeclarations;
use crate::semantic::{
    target_resource::{wire::closed_wire::*, *},
    target_types::*,
    validate::*,
};

pub(in crate::semantic::render::typescript) struct Emission<'a> {
    pub output: OutputOwner,
    pub codec_runtime: Option<PreparedCodecRuntimeResourceV1>,
    pub codec_imports: Vec<CodecRuntimeImportV1>,
    #[cfg(test)]
    pub bindings: Vec<BindingDeclarations<'a>>,
    pub factories: Vec<FactoryEmission<'a>>,
    pub codec_functions: Vec<crate::semantic::target_binding_plan::CodecProgramFunctionSpanV1>,
}
pub(in crate::semantic::render::typescript::package) struct Draft {
    pub output: super::output::TypeDraft,
    pub projection: Option<TargetResourceProjectionV1>,
    /// Request codec index for each generated operation; ordinary output leaves this empty.
    pub codec_requests: Vec<Option<usize>>,
    pub codec_functions: Vec<crate::semantic::target_binding_plan::CodecProgramFunctionSpanV1>,
}
impl Drop for Draft {
    fn drop(&mut self) {
        self.projection.take().discard(&mut self.output.cleanup);
    }
}
impl Draft {
    pub(in crate::semantic::render::typescript::package) fn new(
        binding: TargetRequestBindingV1,
        cleanup: Cleanup,
    ) -> Self {
        Self {
            output: super::output::TypeDraft::empty(cleanup),
            codec_requests: Vec::new(),
            codec_functions: Vec::new(),
            projection: Some(TargetResourceProjectionV1 {
                binding,
                declarations: vec![],
                definitions: vec![],
                type_map: vec![],
                layouts: vec![],
                operation_links: vec![],
                symbol_bindings: vec![],
                helper_imports: vec![],
                codec_projections: vec![],
                range_bindings: vec![],
                range_companion: None,
            }),
        }
    }
    pub(in crate::semantic::render::typescript::package) fn types(&self) -> &TargetTypesV1 {
        self.output.read()
    }
    pub(in crate::semantic::render::typescript::package) fn parts(
        &mut self,
    ) -> (&mut TargetTypesV1, &mut TargetResourceProjectionV1) {
        (
            self.output.write(),
            self.projection.as_mut().expect("live projection draft"),
        )
    }
}
pub(in crate::semantic::render::typescript::package) fn rejected(
    error: TargetResourceReadErrorV1,
) -> RenderRejected {
    RenderRejected {
        code: match error {
            TargetResourceReadErrorV1::Limit => RenderRejectCode::Limit,
            TargetResourceReadErrorV1::MissingReference => RenderRejectCode::MissingHelper,
            TargetResourceReadErrorV1::DuplicateKey | TargetResourceReadErrorV1::SymbolMismatch => {
                RenderRejectCode::NameCollision
            }
            _ => RenderRejectCode::ContractMismatch,
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript::package) fn reserve<'r, T>(
    count: usize,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<Vec<T>, crate::semantic::render_control::SourceTypeRenderErrorV1> {
    owner.admit_items(count as u64)?;
    let mut values = Vec::new();
    if values.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(TargetResourceReadErrorV1::Limit));
    }
    Ok(values)
}
