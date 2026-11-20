//! Candidate native roles originate in checked operations and real selected CPP ports.
use super::*;
use crate::semantic::target_binding_plan::*;
/// Original checked native operation paired with its selected physical CPP port.
pub struct CppNativeBindingChoiceV1<'a> {
    /// Complete original operation key, signature and requirements.
    pub operation: BindingOperationInputV1<'a>,
    /// Independently selected SDK numeric port.
    pub port: CppNativeNumericPortV1,
    /// All original call-site origins for this canonical operation.
    pub origins: Vec<OriginId>,
}
impl CppValueRootSelectionV1<'_> {
    /// Construct a candidate canonical plan; the shared binding pre-validator must still admit it.
    pub fn native_binding_plan_with_work_v1(
        &self,
        facts: &TargetBindingPreInputsV1<'_>,
        choices: &[CppNativeBindingChoiceV1<'_>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<TargetBindingPlanV1, SourceTypeRenderErrorV1> {
        let mut instances = Vec::new();
        work.admit_items(choices.len() as u64)?;
        instances
            .try_reserve_exact(choices.len())
            .map_err(|_| allocation())?;
        for choice in choices {
            let original = &choice.operation;
            let signature = work.with_wire(
                self.request,
                |k| {
                    if original.control.is_some()
                        || original.accepts_callable
                        || original.runtime_required
                    {
                        return Err(TargetResourceReadErrorV1::HelperMismatch);
                    }
                    let mut parameters = Vec::new();
                    k.admit_items(original.parameters.len() as u64)?;
                    parameters
                        .try_reserve_exact(original.parameters.len())
                        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                    for parameter in original.parameters {
                        parameters.push(BindingParameterV1::Source {
                            r#type: k.copy(&parameter.r#type)?,
                            ownership: parameter.ownership,
                        });
                    }
                    Ok(BindingEntrySignatureV1 {
                        context: BindingEntryContextV1::Call,
                        parameters,
                        returns: BindingReturnV1::Call {
                            result: k.copy(original.result)?,
                            ownership: original.signature.return_ownership,
                        },
                    })
                },
                wire_error,
            )?;
            let rows = self.numeric_call_representations(choice.port, &signature, work)?;
            let adapter = self.numeric_call_adapter(choice.port, &signature, &rows, work)?;
            let module = work.with_wire(
                self.request,
                |k| {
                    k.admit_items(2)?;
                    let mut parts = Vec::new();
                    parts
                        .try_reserve_exact(2)
                        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                    parts.push(copy_text("lwy_generated", k)?);
                    parts.push(copy_text("SourceModule", k)?);
                    Ok(parts)
                },
                wire_error,
            )?;
            let symbols = allocate_target_binding_symbols_with_work_v1(
                self.request,
                original.leaf,
                original.key,
                TargetConventionV1::Leaf,
                &BindingSymbolLocationV1 {
                    package: &facts.package.package,
                    module: &module,
                    kind: TargetSymbolKindV1::StaticFunction,
                    token_limit: facts.name_limits.token,
                    qualified_limit: facts.name_limits.qualified,
                },
                facts.package,
                facts.occupied,
                &choice.origins,
                work,
            )?;
            let instance = work.with_wire(
                self.request,
                |k| {
                    let [(BindingRoleKindV1::Call, target)] = symbols.roles.as_slice() else {
                        return Err(TargetResourceReadErrorV1::HelperMismatch);
                    };
                    let mut requirements = copy_slice(original.requirements, k)?;
                    let selected = &adapter.binding.requirement;
                    let mut existing = None;
                    for (index, requirement) in requirements.iter().enumerate() {
                        k.unit()?;
                        if k.equal(&requirement.contract_id, &selected.contract_id)? {
                            if existing.is_some() {
                                return Err(TargetResourceReadErrorV1::DuplicateKey);
                            }
                            existing = Some(index);
                        }
                    }
                    if let Some(index) = existing {
                        let prior = &mut requirements[index];
                        if !k.equal(&prior.revision, &selected.revision)? {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        for symbol in &selected.symbols {
                            if !k.contains(&prior.symbols, symbol)? {
                                k.admit_items(1)?;
                                prior
                                    .symbols
                                    .try_reserve(1)
                                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                                prior.symbols.push(k.copy(symbol)?);
                            }
                        }
                        k.sort(&mut prior.symbols, |s| s)?;
                    } else {
                        k.admit_items(1)?;
                        requirements
                            .try_reserve(1)
                            .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                        requirements.push(k.copy(selected)?);
                    }
                    k.sort(&mut requirements, |r| &r.contract_id)?;
                    k.admit_items(1)?;
                    let mut roles = Vec::new();
                    roles
                        .try_reserve_exact(1)
                        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                    roles.push(BindingRoleV1 {
                        role: BindingRoleKindV1::Call,
                        target: k.copy(target)?,
                        abi: k.copy(&adapter.binding.abi)?,
                        signature: k.copy(&signature)?,
                    });
                    Ok(BindingInstanceV1 {
                        leaf: copy_text(original.leaf, k)?,
                        key: k.copy(original.key)?,
                        signature_basis: SignatureBasisV1::DeclarationSignature(
                            k.copy(original.signature)?,
                        ),
                        normalized_signature: k.copy(original.signature)?,
                        visibility: original.visibility,
                        convention: TargetConventionV1::Leaf,
                        selection: k.copy(adapter.binding)?,
                        roles,
                        control: None,
                        requirements,
                        origins: k.copy(&choice.origins)?,
                    })
                },
                wire_error,
            )?;
            instances.push(instance);
        }
        work.with_wire(
            self.request,
            |k| {
                Ok(TargetBindingPlanV1 {
                    schema: copy_text("lwy.target-binding-plan", k)?,
                    major: 1,
                    minor: u32::from(facts.index.iter().any(|r| {
                        matches!(
                            &r.disposition,
                            LeafDispositionKindV1::AssociatedDeclarationTemplate { .. }
                        )
                    })),
                    contract: k.copy(facts.contract)?,
                    binding: k.copy(facts.binding)?,
                    library: k.copy(facts.library)?,
                    bundle_content: k.copy(facts.bundle_content)?,
                    index: copy_slice(facts.index, k)?,
                    instances,
                })
            },
            wire_error,
        )
    }
}
fn copy_text(
    value: &str,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<String, TargetResourceReadErrorV1> {
    k.admit_items(value.len() as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(value.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    out.push_str(value);
    Ok(out)
}
fn copy_slice<T: crate::semantic::target_resource::wire::closed_wire::Wire>(
    values: &[T],
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<Vec<T>, TargetResourceReadErrorV1> {
    k.admit_items(values.len() as u64)?;
    let mut out = Vec::new();
    out.try_reserve_exact(values.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    for value in values {
        out.push(k.copy(value)?);
    }
    Ok(out)
}
