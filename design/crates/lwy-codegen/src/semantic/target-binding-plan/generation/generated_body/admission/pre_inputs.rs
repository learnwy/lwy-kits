//! Independent call borrows; actual declarations/emissions/links do not exist here.
use crate::semantic::target_binding_plan::generated_body::checks::{
    adapters, artifacts, compare, hash_joins, references,
};
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{
    TargetBindingPlanV1, TargetBindingReadErrorV1 as E, semantic_inputs::SemanticInputs,
};
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
/// Independent public factory selection, without an emitted declaration or digest.
#[derive(Clone, Copy)]
pub struct GeneratedBodyFactoryRequirementV1<'a> {
    /// Exact expected public export.
    pub export: &'a TargetSymbol,
    /// Selected expected registration contract.
    pub signature_contract: &'a Revision,
    /// Genuine existing request origin.
    pub origin: OriginId,
}
/// Complete independent generated-profile inputs selected before emission.
pub struct GeneratedBodyPreInputsV1<'a> {
    /// Actual selected executable profile.
    pub profile: &'a GeneratedBodyProfileV1<'a>,
    /// Complete nonempty selected factory table.
    pub factories: &'a [GeneratedBodyFactoryRequirementV1<'a>],
    /// Independent required operation/role definitions.
    pub definitions: &'a [GeneratedBodyDefinitionV1<'a>],
    /// Independently approved wrappers.
    pub wrappers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Independently approved helper ports.
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    /// Independently approved value/control representations.
    pub representations: &'a [GeneratedBodyRepresentationInputV1<'a>],
    /// Selected public closure, already frozen in the original request.
    pub contracts: &'a [HelperContract],
}
pub(in crate::semantic::target_binding_plan) fn validate(
    body: &GeneratedBodyPreInputsV1<'_>,
    plan: &TargetBindingPlanV1,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if body.profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory
        || !k.equal(body.profile.profile, &inputs.package.profile)?
    {
        return Err(R::RequestMismatch.into());
    }
    let capability = body.profile.factory_link.ok_or(R::HelperMismatch)?;
    artifacts::revision(body.profile.contract, k)?;
    if !k.equal(&capability.contract, body.profile.contract)? || body.factories.is_empty() {
        return Err(R::HelperMismatch.into());
    }
    k.order(body.contracts, |c| &c.id)?;
    for contract in body.contracts {
        let frozen = k
            .find(&inputs.view.request.helper_contracts, &contract.id, |c| {
                &c.id
            })?
            .ok_or(R::MissingReference)?;
        if !k.equal(contract, frozen)? {
            return Err(R::HelperMismatch.into());
        }
    }
    for wrapper in body.wrappers {
        adapters::prepared(
            *wrapper,
            body.wrappers,
            body.contracts,
            body.representations,
            inputs,
            k,
        )?;
    }
    for helper in body.helpers {
        adapters::prepared(
            *helper,
            body.helpers,
            body.contracts,
            body.representations,
            inputs,
            k,
        )?;
    }
    for representation in body.representations {
        artifacts::revision(representation.revision, k)?;
        references::prepared_value(representation.value, inputs, k)?;
        hash_joins::representation(*representation, body, inputs, k)?;
        adapters::selected(representation.binding, body.contracts, inputs, k)?;
    }
    for (i, factory) in body.factories.iter().enumerate() {
        k.unit()?;
        if !k.equal(factory.signature_contract, body.profile.contract)?
            || !k.equal(&factory.export.package, &inputs.package.package)?
        {
            return Err(R::HelperMismatch.into());
        }
        if k.find(&inputs.view.origins.entries, &factory.origin, |o| &o.id)?
            .is_none()
        {
            return Err(R::MissingReference.into());
        }
        k.ident(&factory.export.name)?;
        for token in &factory.export.module {
            k.ident(token)?;
        }
        name(factory.export, inputs, k)?;
        for prior in &body.factories[..i] {
            if artifacts::same_namespace(factory.export, prior.export, k)? {
                return Err(E::NameCollision);
            }
        }
    }
    for (i, definition) in body.definitions.iter().enumerate() {
        k.unit()?;
        for prior in &body.definitions[..i] {
            if compare::entry(definition.entry, prior.entry, k)? {
                return Err(R::DuplicateKey.into());
            }
        }
        let mut found = false;
        for factory in body.factories {
            if k.equal(definition.factory, factory.export)? {
                found = true;
            }
        }
        if !found || !k.equal(&definition.implementation.package, &inputs.package.package)? {
            return Err(R::MissingReference.into());
        }
        if k.find(&inputs.view.origins.entries, &definition.origin, |o| &o.id)?
            .is_none()
        {
            return Err(R::MissingReference.into());
        }
        artifacts::member(definition.member_path, inputs.name_limits, k)?;
        k.ident(&definition.implementation.name)?;
        for token in &definition.implementation.module {
            k.ident(token)?;
        }
        name(definition.implementation, inputs, k)?;
        for factory in body.factories {
            if artifacts::same_namespace(factory.export, definition.implementation, k)? {
                return Err(E::NameCollision);
            }
        }
        for prior in &body.definitions[..i] {
            if artifacts::same_namespace(prior.implementation, definition.implementation, k)?
                || (k.equal(prior.factory, definition.factory)?
                    && artifacts::same_member(prior.member_path, definition.member_path, k)?)
            {
                return Err(E::NameCollision);
            }
        }
        match definition.entry {
            GeneratedBodyEntryV1::Binding { leaf, key, role } => {
                let mut found = false;
                for instance in &plan.instances {
                    if crate::semantic::target_binding_plan::syntax::same(leaf, &instance.leaf, k)?
                        && k.equal(key, &instance.key)?
                    {
                        let actual = k
                            .find(&instance.roles, &role, |r| &r.role)?
                            .ok_or(R::MissingReference)?;
                        if definition.wrapper.binding.convention != instance.convention
                            || !compare::signature(
                                definition.signature,
                                GeneratedBodySignatureV1::Binding(&actual.signature),
                                k,
                            )?
                            || !compare::control(definition.control, instance.control.as_ref(), k)?
                            || !k.contains(&instance.origins, &definition.origin)?
                        {
                            return Err(R::HelperMismatch.into());
                        }
                        found = true;
                    }
                }
                if !found {
                    return Err(R::MissingReference.into());
                }
            }
            GeneratedBodyEntryV1::TypeOperation {
                type_id,
                role,
                member,
            } => {
                if k.find(&inputs.view.request.graph.nodes, &type_id, |n| &n.id)?
                    .is_none()
                {
                    return Err(R::MissingReference.into());
                }
                let GeneratedBodySignatureV1::TypeOperation(signature) = definition.signature
                else {
                    return Err(R::HelperMismatch.into());
                };
                crate::semantic::target_resource::kernel::internal_hasher::signature(
                    type_id,
                    role,
                    member,
                    signature,
                    inputs.view.request,
                    inputs.view.definitions,
                    k,
                )?;
                match (signature.convention, definition.control) {
                    (TargetConventionV1::Leaf, None) => {}
                    (
                        TargetConventionV1::CallbackFrame | TargetConventionV1::RuntimeIntrinsic,
                        Some(control),
                    ) => crate::semantic::target_binding_plan::controls::channels_for_convention(
                        control,
                        signature.convention,
                        inputs,
                        k,
                    )?,
                    _ => return Err(R::HelperMismatch.into()),
                }
            }
            GeneratedBodyEntryV1::CodecOperation {
                type_id,
                role,
                identity,
            } => {
                if !role.is_codec() {
                    return Err(R::ProjectionMismatch.into());
                }
                let mut selected = None;
                for codec in &inputs.view.request.codecs {
                    k.unit()?;
                    if codec.root == type_id && k.equal(&codec.identity, identity)? {
                        if selected.is_some() {
                            return Err(R::DuplicateKey.into());
                        }
                        selected = Some(codec);
                    }
                }
                let codec = selected.ok_or(R::MissingReference)?;
                let GeneratedBodySignatureV1::TypeOperation(signature) = definition.signature
                else {
                    return Err(R::HelperMismatch.into());
                };
                if role == ValueOperationRoleV1::CodecValue {
                    let TargetTypeRefV1::Graph(result) = &signature.returns else {
                        return Err(R::ProjectionMismatch.into());
                    };
                    let node = k
                        .find(&inputs.view.request.graph.nodes, result, |n| &n.id)?
                        .ok_or(R::MissingReference)?;
                    if signature.context != TargetContextV1::Call
                        || !signature.parameters.is_empty()
                        || signature.return_ownership
                            != crate::semantic::graph::ReturnOwnership::Value
                        || !matches!(&node.shape, crate::semantic::graph::TypeShape::Codec { value, profile } if *value == type_id && *profile == codec.identity.profile)
                    {
                        return Err(R::ProjectionMismatch.into());
                    }
                }
                match (signature.convention, definition.control) {
                    (TargetConventionV1::Leaf, None) => {}
                    (
                        TargetConventionV1::CallbackFrame | TargetConventionV1::RuntimeIntrinsic,
                        Some(control),
                    ) => crate::semantic::target_binding_plan::controls::channels_for_convention(
                        control,
                        signature.convention,
                        inputs,
                        k,
                    )?,
                    _ => return Err(R::HelperMismatch.into()),
                }
            }
        }
        if !compare::signature(definition.signature, definition.wrapper.signature, k)? {
            return Err(R::HelperMismatch.into());
        }
        adapters::prepared(
            definition.wrapper,
            body.wrappers,
            body.contracts,
            body.representations,
            inputs,
            k,
        )?;
        for helper in definition.helpers {
            adapters::prepared(
                *helper,
                body.helpers,
                body.contracts,
                body.representations,
                inputs,
                k,
            )?;
        }
    }
    for instance in &plan.instances {
        for role in &instance.roles {
            let mut found = false;
            for d in body.definitions {
                if compare::entry(
                    d.entry,
                    GeneratedBodyEntryV1::Binding {
                        leaf: &instance.leaf,
                        key: &instance.key,
                        role: role.role,
                    },
                    k,
                )? {
                    found = true;
                }
            }
            if !found {
                return Err(R::MissingReference.into());
            }
        }
    }
    hash_joins::required(body, inputs, k)?;
    // Target55 must independently verify the complete semantic type-operation set.
    Ok(())
}
fn name(
    target: &TargetSymbol,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut length = target.name.len() as u64;
    if length > u64::from(inputs.name_limits.token.min(inputs.package.symbol_limit)) {
        return Err(R::Limit.into());
    }
    for part in &target.module {
        k.unit()?;
        length = length
            .checked_add(part.len() as u64)
            .and_then(|n| n.checked_add(1))
            .ok_or(R::Limit)?;
    }
    if length > inputs.name_limits.qualified {
        return Err(R::Limit.into());
    }
    for occupied in inputs.occupied {
        if artifacts::same_parts(
            target,
            &occupied.package,
            &occupied.module,
            &occupied.name,
            k,
        )? {
            return Err(E::NameCollision);
        }
    }
    for export in &inputs.view.request.native_exports {
        let a = k.path_key(&target.name)?;
        let b = k.path_key(&export.name)?;
        if k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Err(E::NameCollision);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn factories(
    body: &GeneratedBodyPreInputsV1<'_>,
    actual: &[GeneratedBodyFactoryInputV1<'_>],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if actual.len() != body.factories.len() {
        return Err(R::MissingReference.into());
    }
    for required in body.factories {
        let mut count = 0;
        for actual in actual {
            k.unit()?;
            if k.equal(required.export, actual.export)? {
                count += 1;
                if !k.equal(required.export, &actual.declaration.target)?
                    || actual.declaration.origin != required.origin
                    || !k.equal(required.signature_contract, actual.signature_contract)?
                    || actual.declaration.kind != GeneratedBodyDeclarationKindV1::FactoryExport
                    || actual.declaration.visibility != TargetVisibilityV1::Public
                {
                    return Err(R::HelperMismatch.into());
                }
            }
        }
        if count != 1 {
            return Err(R::DuplicateKey.into());
        }
    }
    Ok(())
}
