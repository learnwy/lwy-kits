//! Prepare binding semantics over fresh or retained checked types.
use super::*;
/// Validate all semantic facts before output exists, using47's real checked tables.
pub fn prepare_target_binding_plan_with_work_v1<'a>(
    candidate: &TargetBindingPlanV1,
    context: &'a TargetBindingPreContextV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetBindingV1<'a>, SourceTypeRenderErrorV1> {
    prepare(candidate, context, None, owner)
}

/// Validate binding facts using the exact pre-emission type checks from this attempt.
pub fn prepare_target_binding_plan_with_prepared_types_v1<'a>(
    candidate: &TargetBindingPlanV1,
    context: &'a TargetBindingPreContextV1<'a>,
    prepared: &'a PreparedTargetTypeInputsV1<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetBindingV1<'a>, SourceTypeRenderErrorV1> {
    prepare(candidate, context, Some(prepared), owner)
}

fn prepare<'a>(
    candidate: &TargetBindingPlanV1,
    context: &'a TargetBindingPreContextV1<'a>,
    retained: Option<&'a PreparedTargetTypeInputsV1<'a>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<PreparedTargetBindingV1<'a>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        context.request,
        |_| Ok::<_, TargetBindingReadErrorV1>(()),
        super::super::super::error::rejected,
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
        super::super::super::error::rejected,
    )?;
    if needs_range {
        let range = owner.range_inputs()?;
        if !range.is_some_and(|range| {
            std::ptr::eq(range.request, context.request)
                && std::ptr::eq(range.validation, context.validation)
        }) {
            return owner.reject(super::super::super::error::rejected(
                R::RequestMismatch.into(),
            ));
        }
    }
    let identity = owner.bind_identity()?;
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: context.internal_hasher,
        structural: context.structural,
        binding: context.binding,
        resource_inputs: context.resource_inputs,
    };
    let types = match retained {
        Some(prepared) => {
            prepared.check_inputs(context.request, &options, context.validation, owner)?;
            PreparedTypes::Retained(prepared)
        }
        None => PreparedTypes::Owned(prepare_target_type_view_with_work_v1(
            context.request,
            &options,
            context.validation,
            owner,
        )?),
    };
    let diagnostic = super::super::super::diagnostics::Context::default();
    let (plan, finite_helpers) = types.with_checked_metadata(
        owner,
        |request, closure, layouts, k| {
            diagnostic.prepare(k, |k| {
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
                    if super::super::super::syntax::same(
                        &native.resource.path,
                        context.artifact_path,
                        k,
                    )? {
                        return Err(R::Integrity.into());
                    }
                }
                diagnostic.stage(k, "binding_copy");
                let mut plan = Owned::copy(candidate, k)?;
                diagnostic.stage(k, "binding_canonicalize");
                crate::semantic::target_binding_plan::resolution::support::canonical::canonicalize(
                    plan.get_mut(),
                    k,
                )?;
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
                diagnostic.stage(k, "binding_semantics");
                let plan = if let Some(original_types) = retained {
                    PreparedBindingPlan::retain(
                        plan,
                        &semantic,
                        facts,
                        original_types,
                        k,
                        &diagnostic,
                    )?
                } else {
                    super::super::super::validate::semantics(
                        plan.get(),
                        &semantic,
                        k,
                        &diagnostic,
                    )?;
                    PreparedBindingPlan::Local(plan)
                };
                diagnostic.stage(k, "binding_names");
                super::super::super::associations::planned_names(
                    plan.get(),
                    &semantic,
                    k,
                    &diagnostic,
                )?;
                diagnostic.stage(k, "binding_selections");
                k.order(&context.structural.bindings, |selection| selection)?;
                for instance in &plan.get().instances {
                    k.unit()?;
                    if !k.contains(&context.structural.bindings, &instance.selection)? {
                        return Err(R::HelperMismatch.into());
                    }
                }
                diagnostic.stage(k, "binding_projections");
                k.order(facts.types, |value| value.source)?;
                for value in facts.types {
                    k.unit()?;
                    super::super::super::projection::matches(
                        value.source,
                        value.target,
                        &semantic,
                        k,
                    )?;
                }
                diagnostic.stage(k, "binding_finite_helpers");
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
                        if super::super::super::syntax::same(
                            input.path,
                            prior.artifact().path.as_str(),
                            k,
                        )? {
                            return Err(R::DuplicateKey.into());
                        }
                    }
                    helpers.push(super::super::super::finite_helper::project(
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
            })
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
