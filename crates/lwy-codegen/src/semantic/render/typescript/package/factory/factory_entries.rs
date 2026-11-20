//! Original binding facts and semantic members choose actual fixed factory registrations.
use super::super::super::{
    factory_source::*,
    family_source::{FamilyMember as M, LeafPort},
    native_types::NativeType,
    representation::*,
};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) struct FactoryEntries<'s, 'a> {
    pub(in crate::semantic::render::typescript::package) plan: &'s TargetBindingPlanV1,
    pub(in crate::semantic::render::typescript::package) operations: &'s [TypeOperationV1],
    pub(in crate::semantic::render::typescript::package) codec_requests: &'a [Option<usize>],
    pub(in crate::semantic::render::typescript::package) types: &'s [NativeType<'s>],
    pub(in crate::semantic::render::typescript::package) native_members:
        &'a [super::super::super::native_members::NativeMemberPlan<'a>],
}
pub(in crate::semantic::render::typescript::package) fn emit<'s, 'f: 's>(
    export: &TargetSymbol,
    body: crate::semantic::render::typescript::package::core::body::Body<'f, 'f>,
    facts: &'f TargetBindingPreInputsV1<'f>,
    input: FactoryEntries<'s, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<LeafFactoryEntry<'s, 'f>>, SourceTypeRenderErrorV1> {
    let FactoryEntries {
        plan,
        operations,
        codec_requests,
        types,
        native_members,
    } = input;
    let request = owner.request();
    let mut entries = reserve(body.len(), owner)?;
    for definition in body.definitions() {
        owner.unit()?;
        if !owner.with_wire(request, |k| k.equal(definition.factory, export), rejected)? {
            continue;
        }
        let [member, compiler] = definition.member_path else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        if !owner
            .compare_bytes(compiler.as_bytes(), b"compiler")?
            .is_eq()
        {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        let (basis, port) = match definition.entry {
            GeneratedBodyEntryV1::Binding { leaf, key, role } => {
                let (operation, compiler) = owner.with_wire(
                    request,
                    |k| {
                        let mut operation = None;
                        for value in facts.operations {
                            k.unit()?;
                            if k.equal(value.key, key)?
                                && k.compare_bytes(value.leaf.as_bytes(), leaf.as_bytes())
                                    .map_err(|_| E::Limit)?
                                    .is_eq()
                            {
                                if operation.is_some() {
                                    return Err(E::DuplicateKey);
                                }
                                operation = Some(value);
                            }
                        }
                        let mut compiler = None;
                        for instance in &plan.instances {
                            k.unit()?;
                            if k.equal(&instance.key, key)?
                                && k.compare_bytes(instance.leaf.as_bytes(), leaf.as_bytes())
                                    .map_err(|_| E::Limit)?
                                    .is_eq()
                            {
                                for value in &instance.roles {
                                    k.unit()?;
                                    if value.role == role {
                                        if compiler.is_some() {
                                            return Err(E::DuplicateKey);
                                        }
                                        compiler = Some(value);
                                    }
                                }
                            }
                        }
                        Ok((
                            operation.ok_or(E::MissingReference)?,
                            compiler.ok_or(E::MissingReference)?,
                        ))
                    },
                    rejected,
                )?;
                (
                    FactoryEntryBasis::Binding {
                        operation,
                        compiler,
                    },
                    LeafPort::Profile,
                )
            }
            GeneratedBodyEntryV1::TypeOperation {
                type_id,
                role,
                member: semantic_member,
            } => {
                let mut operation = None;
                for value in operations {
                    owner.unit()?;
                    if value.type_id != type_id || value.role != role {
                        continue;
                    }
                    let same = match (value.member.as_deref(), semantic_member) {
                        (Some(a), Some(b)) => {
                            owner.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq()
                        }
                        (None, None) => true,
                        _ => false,
                    };
                    if same {
                        if operation.is_some() {
                            return owner.reject(rejected(E::DuplicateKey));
                        }
                        operation = Some(value);
                    }
                }
                let operation = operation.ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference))
                })?;
                (
                    FactoryEntryBasis::TypeOperation(operation),
                    native_port(operation, native_members, owner)?
                        .unwrap_or(member_port(operation, types, owner)?),
                )
            }
            GeneratedBodyEntryV1::CodecOperation {
                type_id,
                role,
                identity,
            } => {
                if !role.is_codec() || operations.len() != codec_requests.len() {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                let mut selected = None;
                for (operation, index) in operations.iter().zip(codec_requests) {
                    owner.unit()?;
                    let Some(index) = index else { continue };
                    let Some(codec) = request.codecs.get(*index) else {
                        return owner.reject(rejected(E::MissingReference));
                    };
                    if operation.type_id == type_id
                        && operation.role == role
                        && codec.root == type_id
                        && owner.with_wire(
                            request,
                            |k| k.equal(&codec.identity, identity),
                            rejected,
                        )?
                    {
                        if selected.is_some() {
                            return owner.reject(rejected(E::DuplicateKey));
                        }
                        selected = Some((operation, *index));
                    }
                }
                let (operation, request_index) = selected.ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference))
                })?;
                let mut codec_type = None;
                for ty in types {
                    owner.unit()?;
                    if matches!(&ty.source.storage, StorageIr::Codec { value, profile }
                        if *value == type_id && *profile == identity.profile)
                    {
                        if codec_type.is_some() {
                            return owner.reject(rejected(E::DuplicateKey));
                        }
                        codec_type = Some(ty.source.id);
                    }
                }
                let Some(ty) = codec_type else {
                    return owner.reject(rejected(E::MissingReference));
                };
                (
                    FactoryEntryBasis::CodecOperation(operation, identity),
                    LeafPort::Codec {
                        ty,
                        request_index,
                        role,
                    },
                )
            }
        };
        let port = dynamic_port(definition.ports, types, owner)?.unwrap_or(port);
        entries.push(LeafFactoryEntry {
            basis,
            port,
            implementation: definition.implementation,
            member,
            origin: definition.origin,
            adapters: definition.ports,
        });
    }
    Ok(entries)
}

fn dynamic_port(
    ports: EmittedPorts<'_>,
    types: &[NativeType<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<LeafPort>, SourceTypeRenderErrorV1> {
    let EmittedPorts::V2 {
        wrapper: GeneratedBodyAdapterInputV2::CodecV1(binding),
        ..
    } = ports
    else {
        return Ok(None);
    };
    let CodecImplementationRecipeV1::DynamicFamily { role } = binding.recipe else {
        return Ok(None);
    };
    let mut selected = None;
    for ty in types {
        owner.unit()?;
        if matches!(&ty.source.storage, StorageIr::Codec { value, profile }
            if *value == binding.value && *profile == binding.profile)
            && selected.replace(ty.source.id).is_some()
        {
            return owner.reject(rejected(E::DuplicateKey));
        }
    }
    let ty =
        selected.ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference)))?;
    let Some(receiver) = binding.signature.parameters.first() else {
        return owner.reject(rejected(E::MissingReference));
    };
    if receiver.r#type != TargetTypeRefV1::Graph(ty) {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    Ok(Some(LeafPort::CodecDynamic { ty, role }))
}

fn member_port(
    operation: &TypeOperationV1,
    types: &[NativeType<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<LeafPort, SourceTypeRenderErrorV1> {
    use ValueOperationRoleV1 as R;
    let ty = super::super::super::native_types::find(operation.type_id, types, owner)?;
    if operation.role == R::Make
        && matches!(
            ty.source.storage,
            StorageIr::Scalar(ScalarStorage::UnitToken)
        )
    {
        return Ok(LeafPort::Unit);
    }
    let member = match operation.role {
        R::Make => Some(M::Make),
        R::Clone => Some(M::Clone),
        R::Release => Some(M::Release),
        R::Equal => Some(M::Equal),
        R::HashInternal => Some(M::Hash),
        R::Compare => Some(M::Compare),
        R::Debug => Some(M::Debug),
        R::Validate => Some(M::Validate),
        R::Project | R::Update => match &ty.source.storage {
            StorageIr::Root(RootPayload::Record { fields, .. }) => {
                let Some(name) = &operation.member else {
                    return owner.reject(rejected(E::SymbolMismatch));
                };
                let mut selected = None;
                for (index, field) in fields.iter().enumerate() {
                    owner.unit()?;
                    if owner
                        .compare_bytes(field.name.as_bytes(), name.as_bytes())?
                        .is_eq()
                    {
                        let Ok(index) = u32::try_from(index) else {
                            return owner.reject(rejected(E::Limit));
                        };
                        selected = Some(if operation.role == R::Update {
                            M::Update(index)
                        } else {
                            M::Field(index)
                        });
                    }
                }
                Some(selected.ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference))
                })?)
            }
            StorageIr::Root(RootPayload::Newtype { .. }) => Some(M::Underlying),
            StorageIr::Root(RootPayload::Enum { .. } | RootPayload::Union { .. }) => Some(M::Tag),
            StorageIr::Root(RootPayload::Sum(_)) => Some(M::Project),
            _ => None,
        },
        R::CaseMake => match &ty.source.storage {
            StorageIr::Root(RootPayload::Sum(_)) => {
                super::super::super::family_source::builtin_member(
                    &ty.source.storage,
                    operation.member.as_deref(),
                    owner,
                )?
            }
            StorageIr::Root(RootPayload::Enum { cases, .. }) => {
                let mut selected = None;
                for (index, case) in cases.iter().enumerate() {
                    owner.unit()?;
                    if let Some(name) = &operation.member {
                        if owner
                            .compare_bytes(case.name.as_bytes(), name.as_bytes())?
                            .is_eq()
                        {
                            selected = u32::try_from(index).ok().map(M::Case);
                        }
                    }
                }
                selected
            }
            StorageIr::Root(RootPayload::Union { cases, .. }) => {
                let mut selected = None;
                for (index, case) in cases.iter().enumerate() {
                    owner.unit()?;
                    if let Some(name) = &operation.member {
                        if owner
                            .compare_bytes(case.name.as_bytes(), name.as_bytes())?
                            .is_eq()
                        {
                            selected = u32::try_from(index).ok().map(M::Case);
                        }
                    }
                }
                selected
            }
            _ => None,
        },
        // These ports are independently supplied code/image owners; choosing
        // one never invents a Callable, affine or Codec representation issuer.
        _ => None,
    };
    Ok(match member {
        Some(member) => LeafPort::Family {
            ty: operation.type_id,
            member,
        },
        None => LeafPort::Profile,
    })
}

fn native_port(
    operation: &TypeOperationV1,
    plans: &[super::super::super::native_members::NativeMemberPlan<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<LeafPort>, SourceTypeRenderErrorV1> {
    let mut result = None;
    for (index, plan) in plans.iter().enumerate() {
        owner.unit()?;
        if plan.receiver == operation.type_id && plan.role() == operation.role {
            if result.is_some() {
                return owner.reject(rejected(E::DuplicateKey));
            }
            if !owner.with_wire(
                owner.request(),
                |k| k.equal(&operation.signature, plan.signature.read()),
                rejected,
            )? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            result = Some(LeafPort::Native(index));
        }
    }
    Ok(result)
}
