//! S1–S3 preparation and the final bridge retain the same private work identity.
use super::super::owner::{Owned, PreparedBindingPlan};
use super::super::*;
use super::semantic_inputs::{Metadata, Origins, SemanticInputs};
use crate::semantic::{render_control::*, symbol::*, target_resource::*};
use TargetResourceReadErrorV1 as R;
mod codec;
mod codec_source;
mod admission;
pub use admission::{
    prepare_target_binding_plan_with_prepared_types_v1, prepare_target_binding_plan_with_work_v1,
};

// Remove when ordinary preparation reuses funded storage with the same Work, lifetime and borrowed path.
#[expect(
    clippy::large_enum_variant,
    reason = "Inline owned preparation outlives the stack and retained inputs stay exact borrows."
)]
enum PreparedTypes<'a> {
    Owned(PreparedTargetTypeViewV1),
    Retained(&'a PreparedTargetTypeInputsV1<'a>),
}
impl std::ops::Deref for PreparedTypes<'_> {
    type Target = PreparedTargetTypeViewV1;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Owned(view) => view,
            Self::Retained(inputs) => inputs.view(),
        }
    }
}
/// Private owned canonical input, checked types and retained actual finite bodies.
pub struct PreparedTargetBindingV1<'a> {
    plan: PreparedBindingPlan<'a>,
    types: PreparedTypes<'a>,
    finite_helpers: Vec<FiniteSyntaxHelperV1>,
    context: &'a TargetBindingPreContextV1<'a>,
    identity: WorkIdentity,
}
/// Call-bounded checked views; each later lookup keeps the original work owner.
pub struct PreparedTargetBindingViewV1<'a> {
    /// Canonical structurally checked neutral plan, not a compiler proof.
    pub plan: &'a TargetBindingPlanV1,
    /// Real resource-independent checked type view.
    pub types: &'a PreparedTargetTypeViewV1,
    /// Materialized finite bytes and verified frozen helper contracts.
    pub finite_helpers: &'a [FiniteSyntaxHelperV1],
}
impl PreparedTargetBindingV1<'_> {
    /// Validate independent generated inputs before emission under this original attempt.
    /// Target semantic operation completeness remains the renderer's required stage.
    pub fn validate_generated_pre_inputs_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV1<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        self.types.with_checked_metadata(
            owner,
            |request, closure, layouts, k| {
                let inputs = SemanticInputs {
                    facts: *self.context.facts,
                    view: Metadata {
                        request,
                        declarations: &closure.declarations,
                        definitions: &closure.definitions,
                        type_map: &closure.type_map,
                        layouts,
                        origins: Origins::new(&request.origins),
                    },
                    final_input: None,
                };
                self.hasher_representations(body.representations, k)?;
                super::generated_body::validate_pre(body, self.plan.get(), &inputs, k)
            },
            super::super::error::rejected,
        )
    }
    fn hasher_representations(
        &self,
        representations: &[GeneratedBodyRepresentationInputV1<'_>],
        k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
    ) -> Result<(), TargetBindingReadErrorV1> {
        if let Some(expected) = self.context.internal_hasher {
            for representation in representations {
                k.unit()?;
                if let GeneratedBodyValueV1::TypeParameter(parameter) = representation.value {
                    for approval in expected.admission.approved {
                        k.unit()?;
                        if let crate::semantic::target_types::TargetTypeRefV1::Library {
                            declaration,
                            arguments,
                        } = &parameter.r#type
                        {
                            if arguments.is_empty()
                                && k.equal(declaration, &approval.declaration.symbol)?
                                && (!k.equal(
                                    representation.revision,
                                    approval.representation_contract,
                                )? || !k
                                    .equal(representation.binding, approval.argument_issuer)?)
                            {
                                return Err(R::HelperMismatch.into());
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
    /// Join independent factory targets, origins and contracts to actual emission
    /// before calling the unchanged generated finalizer on this same owner.
    pub(in crate::semantic) fn match_generated_factories_with_work_v1(
        &self,
        body: &GeneratedBodyPreInputsV1<'_>,
        actual: &[GeneratedBodyFactoryInputV1<'_>],
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.validate_generated_pre_inputs_with_work_v1(body, owner)?;
        owner.with_wire(
            self.context.request,
            |k| super::generated_body::match_factories(body, actual, k),
            super::super::error::rejected,
        )
    }
    /// Reject a new ledger even when all borrowed request/control values match.
    pub fn read_with_work<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetBindingViewV1<'s>, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.unit()?;
        owner.poll()?;
        Ok(PreparedTargetBindingViewV1 {
            plan: self.plan.get(),
            types: &self.types,
            finite_helpers: &self.finite_helpers,
        })
    }
    /// Admit the composed candidate independently while sharing any exact retained type checks.
    pub fn assemble_target_types_with_work_v1(
        &self,
        types: &crate::semantic::target_types::TargetTypesV1,
        projection: &TargetResourceProjectionV1,
        options: &TargetTypeAssemblyOptionsV1<'_>,
        validation: &crate::semantic::validate::RenderValidationContext,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<PreparedTargetTypesV1, SourceTypeRenderErrorV1> {
        match &self.types {
            PreparedTypes::Retained(prepared) => {
                prepared.check_inputs(self.context.request, options, validation, owner)?;
                prepared.assemble_with_work_v1(types, projection, owner)
            }
            PreparedTypes::Owned(_) => prepare_target_types_with_work_v1(
                owner.request(),
                types,
                projection,
                options,
                validation,
                owner,
            ),
        }
    }

    #[cfg(feature = "semantic-cpp")]
    pub(in crate::semantic) fn plan_artifact_for_composition(
        &self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<ComposedBindingArtifact, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        let artifact = owner.with_wire(
            self.context.request,
            |k| self.plan.compose(self.context.artifact_path, k),
            super::super::error::rejected,
        )?;
        owner.unit()?;
        Ok(artifact)
    }

    /// Encode the same canonical prepared plan as an ordinary finite artifact.
    pub fn plan_artifact_with_work_v1(
        &self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.with_wire(
            self.context.request,
            |k| self.plan.encode_artifact(self.context.artifact_path, k),
            super::super::error::rejected,
        )
    }
}
/// Rejoin actual retained output and typed emission IR under the prepared attempt.
pub fn finalize_target_bound_types_with_work_v1(
    prepared: &PreparedTargetBindingV1<'_>,
    assembly: &PreparedTargetTypesV1,
    declarations: &[BindingArtifactInputV1<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FinalizedTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check_identity(&prepared.identity)?;
    let actual = assembly.read_with_work(owner)?;
    prepared.types.with_checked_metadata(
        owner,
        |_, closure, _, k| {
            let resource = actual.resource.admitted_data();
            if !k.equal(&closure.definitions, &resource.definitions)?
                || !k.equal(&closure.declarations, &resource.declarations)?
                || !k.equal(&closure.type_map, &resource.type_map)?
                || !k.equal(prepared.context.binding, &resource.binding)?
            {
                return Err(R::ProjectionMismatch);
            }
            Ok(())
        },
        |error: R| super::super::error::rejected(error.into()),
    )?;
    super::bound_final::finalize_inputs_with_work(
        prepared.context.request,
        &prepared.plan,
        prepared.context.facts,
        prepared.context.artifact_path,
        &prepared.identity,
        assembly,
        declarations,
        None,
        owner,
    )
}

/// Finalize the complete explicitly selected executable-factory profile under the
/// original owner. Expected definitions and actual emission IR remain independent;
/// no body link is published until full existing final admission also succeeds.
pub fn finalize_generated_target_bound_types_with_work_v1(
    prepared: &PreparedTargetBindingV1<'_>,
    assembly: &PreparedTargetTypesV1,
    declarations: &[BindingArtifactInputV1<'_>],
    body: &GeneratedBodyAdmissionV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<FinalizedTargetBoundTypesV1, SourceTypeRenderErrorV1> {
    owner.check_identity(&prepared.identity)?;
    let retained = prepared.plan.retained_for(assembly).is_some();
    let diagnostic = super::super::diagnostics::Context::default();
    owner.with_wire(
        prepared.context.request,
        |k| {
            diagnostic.finalize(retained, k, "binding_final_hasher", |k| {
                prepared.hasher_representations(body.representations, k)
            })
        },
        |error| diagnostic.rejected(error),
    )?;
    let actual = assembly.read_with_work(owner)?;
    prepared.types.with_checked_metadata(
        owner,
        |_, closure, _, k| {
            diagnostic.finalize(retained, k, "binding_final_metadata", |k| {
                if matches!(&prepared.types, PreparedTypes::Retained(inputs)
                    if assembly.has_prepared_projection_metadata(inputs))
                {
                    k.unit()?;
                    return Ok(());
                }
                let resource = actual.resource.admitted_data();
                if !k.equal(&closure.definitions, &resource.definitions)?
                    || !k.equal(&closure.declarations, &resource.declarations)?
                    || !k.equal(&closure.type_map, &resource.type_map)?
                    || !k.equal(prepared.context.binding, &resource.binding)?
                {
                    return Err(R::ProjectionMismatch.into());
                }
                Ok(())
            })
        },
        |error| diagnostic.rejected(error),
    )?;
    super::bound_final::finalize_inputs_with_work(
        prepared.context.request,
        &prepared.plan,
        prepared.context.facts,
        prepared.context.artifact_path,
        &prepared.identity,
        assembly,
        declarations,
        Some(body),
        owner,
    )
}
