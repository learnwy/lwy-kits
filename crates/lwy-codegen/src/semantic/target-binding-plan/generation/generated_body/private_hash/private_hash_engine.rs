//! Required Graph edges and actual private operands are independent of candidate links.
use crate::semantic::target_binding_plan::generated_body::checks::{adapters, compare};
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{
    TargetBindingInputsV1, TargetBindingReadErrorV1 as E, semantic_inputs::SemanticInputs,
};
use crate::semantic::{
    graph::*,
    request::ByteRange,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
fn hash(entry: GeneratedBodyEntryV1<'_>) -> Option<TypeId> {
    match entry {
        GeneratedBodyEntryV1::TypeOperation {
            type_id,
            role: ValueOperationRoleV1::HashInternal,
            member: None,
        } => Some(type_id),
        _ => None,
    }
}
fn port(
    binding: &TargetHelperBindingV1,
    path: &[&str],
    name: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if binding.target.kind != TargetSymbolKindV1::Function
        || binding.convention != TargetConventionV1::Leaf
        || binding.target.module.len() != path.len()
        || !k
            .compare_bytes(binding.target.name.as_bytes(), name.as_bytes())?
            .is_eq()
        || !k
            .compare_bytes(
                binding.target.package.public_entry.as_bytes(),
                b"@learnwy/app-core/runtime",
            )?
            .is_eq()
    {
        return Err(R::HelperMismatch.into());
    }
    for (a, b) in binding.target.module.iter().zip(path) {
        if !k.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq() {
            return Err(R::HelperMismatch.into());
        }
    }
    Ok(())
}
fn same_consumer(
    a: GeneratedPrivateHashConsumerEmissionV1<'_>,
    b: GeneratedPrivateHashConsumerEmissionV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(a.collection == b.collection
        && a.kind == b.kind
        && compare::declaration(a.factory, b.factory, k)?
        && compare::path(a.member_path, b.member_path, k)?
        && k.equal(a.attachment, b.attachment)?
        && k.equal(a.span, b.span)?)
}
fn same(
    a: Option<&GeneratedPrivateHashEngineEmissionV1<'_>>,
    b: Option<&GeneratedPrivateHashEngineEmissionV1<'_>>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let (a, b) = match (a, b) {
        (None, None) => return Ok(true),
        (Some(a), Some(b)) => (a, b),
        _ => return Ok(false),
    };
    if !compare::adapter(a.registration, b.registration, k)?
        || !compare::representation(a.receiver, b.receiver, k)?
        || !compare::representation(a.issuer, b.issuer, k)?
        || !compare::adapter(a.contribution, b.contribution, k)?
        || !k.equal(a.registration_span, b.registration_span)?
        || a.consumers.len() != b.consumers.len()
    {
        return Ok(false);
    }
    for (a, b) in a.consumers.iter().zip(b.consumers) {
        if !same_consumer(*a, *b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn span(
    span: &ByteRange,
    factory: &GeneratedBodyDeclarationV1,
    needle: &[u8],
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if span.start < factory.span.start || span.end > factory.span.end || span.start >= span.end {
        return Err(R::SymbolMismatch.into());
    }
    let bytes = inputs
        .artifacts
        .get(&factory.emitted.artifact)
        .ok_or(R::Integrity)?;
    let start = usize::try_from(span.start).map_err(|_| R::Limit)?;
    let end = usize::try_from(span.end).map_err(|_| R::Limit)?;
    for boundary in [start, end] {
        k.unit()?;
        if bytes.get(boundary).is_some_and(|byte| byte & 0xc0 == 0x80) {
            return Err(R::SymbolMismatch.into());
        }
    }
    let bytes = bytes.get(start..end).ok_or(R::SymbolMismatch)?;
    let mut found = false;
    for window in bytes.windows(needle.len()) {
        if k.compare_bytes(window, needle)?.is_eq() {
            found = true;
        }
    }
    if !found {
        return Err(R::SymbolMismatch.into());
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn entry(
    link: &GeneratedBodyEntryLinkInputV1<'_>,
    actual: &GeneratedBodyEmissionV1<'_>,
    expected: &GeneratedBodyDefinitionV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !same(link.private_hash, actual.private_hash, k)? {
        return Err(R::SymbolMismatch.into());
    }
    let Some(receiver) = hash(actual.entry) else {
        if actual.private_hash.is_some() {
            return Err(R::ProjectionMismatch.into());
        }
        return Ok(());
    };
    let value = actual.private_hash.ok_or(R::MissingReference)?;
    let [helper] = actual.helpers else {
        return Err(R::HelperMismatch.into());
    };
    let [argument, issuer, result] = actual.wrapper.representations else {
        return Err(R::ProjectionMismatch.into());
    };
    if !compare::adapter(value.registration, expected.wrapper, k)?
        || !compare::adapter(value.registration, actual.wrapper, k)?
        || !compare::representation(value.receiver, *argument, k)?
        || !compare::representation(value.issuer, *issuer, k)?
        || !compare::adapter(value.contribution, *helper, k)?
    {
        return Err(R::HelperMismatch.into());
    }
    port(
        value.registration.binding,
        &["GeneratedModuleBinderV1"],
        "privateHash",
        k,
    )?;
    port(
        value.issuer.binding,
        &["GeneratedModuleBinderV1"],
        "internalHasher",
        k,
    )?;
    port(
        value.contribution.binding,
        &["ValueProtocolBindingsV1"],
        "hashContribution",
        k,
    )?;
    span(
        value.registration_span,
        actual.factory,
        b"binder.privateHash",
        inputs,
        k,
    )?;
    let data = inputs.resource.admitted_data();
    let mut registered = None;
    for operation in &data.api.operations {
        k.unit()?;
        if operation.type_id == receiver
            && operation.role == ValueOperationRoleV1::HashInternal
            && operation.member.is_none()
        {
            let binding = k
                .find(&data.symbol_bindings, &operation.target, |b| &b.target)?
                .ok_or(R::SymbolMismatch)?;
            if binding.declaration_start == value.registration_span.start
                && binding.declaration_end == value.registration_span.end
            {
                registered = Some(binding);
            }
        }
    }
    let registered = registered.ok_or(R::SymbolMismatch)?;
    for binding in [
        value.registration.binding,
        value.receiver.binding,
        value.issuer.binding,
        value.contribution.binding,
        result.binding,
    ] {
        selected_key(&registered.helpers, binding, k)?;
    }
    for (index, consumer) in value.consumers.iter().enumerate() {
        k.unit()?;
        if !compare::declaration(consumer.factory, actual.factory, k)?
            || !compare::path(consumer.member_path, actual.member_path, k)?
        {
            return Err(R::SymbolMismatch.into());
        }
        for prior in &value.consumers[..index] {
            k.unit()?;
            if prior.collection == consumer.collection {
                return Err(R::DuplicateKey.into());
            }
        }
        let collection = k
            .find(&data.request.graph.nodes, &consumer.collection, |n| &n.id)?
            .ok_or(R::MissingReference)?;
        let path = match (&collection.shape, consumer.kind) {
            (TypeShape::Map { key, .. }, GeneratedPrivateHashConsumerKindV1::MapKey)
                if *key == receiver =>
            {
                "map"
            }
            (TypeShape::Set(element), GeneratedPrivateHashConsumerKindV1::SetElement)
                if *element == receiver =>
            {
                "set"
            }
            _ => return Err(R::ProjectionMismatch.into()),
        };
        selected_key(&registered.helpers, consumer.attachment, k)?;
        port(
            consumer.attachment,
            &["GeneratedModuleBinderV1", path],
            "usePrivateHash",
            k,
        )?;
        adapters::selected(
            consumer.attachment,
            admission.contracts,
            &SemanticInputs::from_final(inputs),
            k,
        )?;
        attachment_statement(consumer, receiver, expected, admission, inputs, k)?;
    }
    for collection in &data.request.graph.nodes {
        k.unit()?;
        let required = matches!(collection.shape,TypeShape::Map {key,..} if key==receiver)
            || matches!(collection.shape,TypeShape::Set(element) if element==receiver);
        if required {
            let mut count = 0;
            for consumer in value.consumers {
                k.unit()?;
                if consumer.collection == collection.id {
                    count += 1;
                }
            }
            if count != 1 {
                return Err(R::MissingReference.into());
            }
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn complete(
    admission: &GeneratedBodyAdmissionV1<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut calls = 0usize;
    for factory in admission.factories {
        k.unit()?;
        calls = calls
            .checked_add(factory.private_hash_calls.len())
            .ok_or(R::Limit)?;
    }
    let mut consumers = 0usize;
    for emission in admission.emissions {
        k.unit()?;
        if let Some(hash) = emission.private_hash {
            consumers = consumers
                .checked_add(hash.consumers.len())
                .ok_or(R::Limit)?;
        }
    }
    if calls != consumers {
        return Err(R::MissingReference.into());
    }
    for node in &inputs.resource.admitted_data().request.graph.nodes {
        k.unit()?;
        let receiver = match node.shape {
            TypeShape::Map { key, .. } => Some(key),
            TypeShape::Set(element) => Some(element),
            _ => None,
        };
        if let Some(receiver) = receiver {
            let mut found = 0;
            for emission in admission.emissions {
                k.unit()?;
                if hash(emission.entry) == Some(receiver) {
                    found += 1;
                }
            }
            if found != 1 {
                return Err(R::MissingReference.into());
            }
        }
    }
    Ok(())
}

fn attachment_statement(
    consumer: &GeneratedPrivateHashConsumerEmissionV1<'_>,
    receiver: TypeId,
    expected: &GeneratedBodyDefinitionV1<'_>,
    admission: &GeneratedBodyAdmissionV1<'_>,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut found = None;
    for factory in admission.factories {
        k.unit()?;
        if !k.equal(factory.export, expected.factory)?
            || !compare::declaration(factory.declaration, consumer.factory, k)?
        {
            continue;
        }
        for call in factory.private_hash_calls {
            k.unit()?;
            if call.collection != consumer.collection || call.receiver != receiver {
                continue;
            }
            if found.is_some() {
                return Err(R::DuplicateKey.into());
            }
            found = Some(call);
        }
    }
    let call = found.ok_or(R::MissingReference)?;
    if call.kind != consumer.kind
        || !k.equal(&call.factory, expected.factory)?
        || !compare::path(&call.member_path, expected.member_path, k)?
        || !k.equal(call.attachment, consumer.attachment)?
        || !k.equal(&call.span, consumer.span)?
        || call.span.start < consumer.factory.span.start
        || call.span.end > consumer.factory.span.end
        || call.span.start >= call.span.end
    {
        return Err(R::SymbolMismatch.into());
    }
    let bytes = inputs
        .artifacts
        .get(&consumer.factory.emitted.artifact)
        .ok_or(R::Integrity)?;
    let start = usize::try_from(call.span.start).map_err(|_| R::Limit)?;
    let end = usize::try_from(call.span.end).map_err(|_| R::Limit)?;
    let actual = bytes.get(start..end).ok_or(R::SymbolMismatch)?;
    if !k.compare_bytes(actual, &call.statement)?.is_eq() {
        return Err(R::SymbolMismatch.into());
    }
    Ok(())
}

fn selected_key(
    keys: &[crate::semantic::target_resource::HelperKeyV1],
    binding: &TargetHelperBindingV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for key in keys {
        k.unit()?;
        if k.equal(&key.contract_id, &binding.requirement.contract_id)?
            && k.equal(&key.revision, &binding.requirement.revision)?
            && k.equal(&key.symbol, &binding.symbol_id)?
        {
            return Ok(());
        }
    }
    Err(R::HelperMismatch.into())
}
