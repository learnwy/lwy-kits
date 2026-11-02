//! S1–S3 preparation and the final bridge retain the same private work identity.
use super::{
    owner::Owned,
    semantic_inputs::{Metadata, Origins, SemanticInputs},
    *,
};
use crate::semantic::{render_control::*, symbol::*, target_resource::*};
use TargetResourceReadErrorV1 as R;
/// Private owned canonical input, checked types and retained actual finite bodies.
pub struct PreparedTargetBindingV1<'a> {
    plan: Owned<TargetBindingPlanV1>,
    types: PreparedTargetTypeViewV1,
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
    pub(in crate::semantic) fn validate_generated_pre_inputs_with_work_v1(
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
            super::error::rejected,
        )
    }
    fn hasher_representations(
        &self,
        representations: &[GeneratedBodyRepresentationInputV1<'_>],
        k: &mut crate::semantic::target_resource::closed_wire::Kernel<'_, '_>,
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
                            {
                                if !k.equal(
                                    representation.revision,
                                    approval.representation_contract,
                                )? || !k
                                    .equal(representation.binding, approval.argument_issuer)?
                                {
                                    return Err(R::HelperMismatch.into());
                                }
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
            super::error::rejected,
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
    /// Encode the same canonical prepared plan as an ordinary finite artifact.
    pub fn plan_artifact_with_work_v1(
        &self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
        owner.check_identity(&self.identity)?;
        owner.with_wire(
            self.context.request,
            |k| {
                k.path(self.context.artifact_path)?;
                let bytes = k.key(self.plan.get())?;
                let content = k.digest(&bytes).map_err(|_| R::Limit)?;
                let mut origins = Vec::new();
                for row in &self.plan.get().index {
                    super::admit::insert_origin(&mut origins, row.origin, k)?;
                }
                for instance in &self.plan.get().instances {
                    for origin in &instance.origins {
                        super::admit::insert_origin(&mut origins, *origin, k)?;
                    }
                }
                Ok(ArtifactFile {
                    path: super::symbols::copy_text(self.context.artifact_path, k)?,
                    kind: ArtifactKind::Resource,
                    media_type: "application/vnd.lwy.target-binding-plan+json".into(),
                    bytes,
                    content,
                    origin_ids: origins,
                })
            },
            super::error::rejected,
        )
    }
}
/// Validate all semantic facts before output exists, using47's real checked tables.
pub fn prepare_target_binding_plan_with_work_v1<'a>(
    candidate: &TargetBindingPlanV1,
    context: &'a TargetBindingPreContextV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetBindingV1<'a>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        context.request,
        |_| Ok::<_, TargetBindingReadErrorV1>(()),
        super::error::rejected,
    )?;
    let needs_range = owner.with_wire(
        context.request,
        |k| {
            let mut required = false;
            for node in &context.request.graph.nodes {
                k.unit()?;
                required |= matches!(&node.shape, crate::semantic::graph::TypeShape::Range(_));
            }
            Ok::<_, TargetBindingReadErrorV1>(required)
        },
        super::error::rejected,
    )?;
    if needs_range {
        let range = owner.range_inputs()?;
        if !range.is_some_and(|range| {
            std::ptr::eq(range.request, context.request)
                && std::ptr::eq(range.validation, context.validation)
        }) {
            return owner.reject(super::error::rejected(R::RequestMismatch.into()));
        }
    }
    let identity = owner.bind_identity()?;
    let types = prepare_target_type_view_with_work_v1(
        context.request,
        &TargetTypeAssemblyOptionsV1 {
            internal_hasher: context.internal_hasher,
            structural: context.structural,
            binding: context.binding,
            resource_inputs: context.resource_inputs,
        },
        context.validation,
        owner,
    )?;
    let diagnostic = super::diagnostics::Context::default();
    let (plan, finite_helpers) = types.with_checked_metadata(
        owner,
        |request, closure, layouts, k| {
            let facts = context.facts;
            if !k.equal(facts.binding, context.binding)?
                || !k.equal(facts.package, &context.structural.package)?
            {
                return Err(TargetBindingReadErrorV1::Resource(R::RequestMismatch));
            }
            k.path(context.artifact_path)?;
            if context.artifact_path.len() as u64 > facts.name_limits.path
                || context.artifact_path == "lwy.target-type-resource.v1.json"
            {
                return Err(R::Integrity.into());
            }
            for native in facts.native_events {
                k.unit()?;
                if super::syntax::same(&native.resource.path, context.artifact_path, k)? {
                    return Err(R::Integrity.into());
                }
            }
            let mut plan = Owned::copy(candidate, k)?;
            super::canonical::canonicalize(plan.get_mut(), k)?;
            let semantic = SemanticInputs {
                facts: *facts,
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
            super::validate::semantics(plan.get(), &semantic, k, &diagnostic)?;
            for instance in &plan.get().instances {
                k.unit()?;
                for operation in facts.operations {
                    k.unit()?;
                    let normalized = super::key::canonical(operation.key, k)?;
                    if super::syntax::same(&instance.leaf, operation.leaf, k)?
                        && k.equal(&instance.key, normalized.get())?
                    {
                        if let Some(control) = operation.control {
                            super::controls::channels(control, instance, &semantic, k)?;
                        }
                    }
                }
            }
            super::associations::planned_names(plan.get(), &semantic, k, &diagnostic)?;
            k.order(&context.structural.bindings, |selection| selection)?;
            for instance in &plan.get().instances {
                k.unit()?;
                if !k.contains(&context.structural.bindings, &instance.selection)? {
                    return Err(R::HelperMismatch.into());
                }
            }
            k.order(facts.types, |value| value.source)?;
            for value in facts.types {
                k.unit()?;
                super::projection::matches(value.source, value.target, &semantic, k)?;
            }
            k.admit_items(facts.finite_helpers.len() as u64)
                .map_err(|_| R::Limit)?;
            let mut helpers: Vec<FiniteSyntaxHelperV1> = Vec::new();
            helpers
                .try_reserve_exact(facts.finite_helpers.len())
                .map_err(|_| R::Limit)?;
            for input in facts.finite_helpers {
                k.unit()?;
                let instance = k
                    .find(&plan.get().instances, &input.body.key, |i| &i.key)?
                    .ok_or(R::HelperMismatch)?;
                if input.path == context.artifact_path {
                    return Err(R::Integrity.into());
                }
                for prior in &helpers {
                    if super::syntax::same(input.path, prior.artifact().path.as_str(), k)? {
                        return Err(R::DuplicateKey.into());
                    }
                }
                helpers.push(super::finite_helper::project(
                    request,
                    input.body,
                    &FiniteSyntaxHelperInputsV1 {
                        contract: facts.contract,
                        package: facts.package,
                        implementation: input.package,
                        dependencies: input.dependencies,
                        path: input.path,
                        origins: &instance.origins,
                    },
                    k,
                )?);
            }
            Ok::<_, TargetBindingReadErrorV1>((plan, helpers))
        },
        |error| diagnostic.rejected(error),
    )?;
    owner.poll()?;
    Ok(PreparedTargetBindingV1 {
        plan,
        types,
        finite_helpers,
        context,
        identity,
    })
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
        |error: R| super::error::rejected(error.into()),
    )?;
    super::bound_final::finalize_inputs_with_work(
        prepared.context.request,
        prepared.plan.get(),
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
    owner.with_wire(
        prepared.context.request,
        |k| prepared.hasher_representations(body.representations, k),
        super::error::rejected,
    )?;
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
        |error: R| super::error::rejected(error.into()),
    )?;
    super::bound_final::finalize_inputs_with_work(
        prepared.context.request,
        prepared.plan.get(),
        prepared.context.facts,
        prepared.context.artifact_path,
        &prepared.identity,
        assembly,
        declarations,
        Some(body),
        owner,
    )
}
