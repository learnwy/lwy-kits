//! Necessary semantic obligations come from the original graph, never output.
//!
//! This checks the unambiguous member/protocol obligations. It does not stand in
//! for the complete profile signature/codec/control planner required before a
//! generated route can publish. In particular a successful check is no proof
//! that an unimplemented family is available.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::TypeEmissionRequest,
    target_binding_plan::{GeneratedBodyDefinitionV1, GeneratedBodyEntryV1},
    target_resource::SourceTargetWorkV1,
    target_types::ValueOperationRoleV1 as Role,
    validate::*,
};

#[cfg(test)]
use crate::semantic::{target_resource::SymbolBindingV1, target_types::TargetTypeApiV1};

struct OperationFact<'a> {
    type_id: TypeId,
    role: Role,
    member: Option<&'a str>,
    origin: OriginId,
}

fn rejected(origin: OriginId, code: RenderRejectCode) -> RenderRejected {
    RenderRejected {
        code,
        issue: ValidationIssue::Symbol,
        diagnostics: vec![RenderDiagnostic {
            code: "render.typescript.required_operation".into(),
            severity: Severity::Error,
            message: "Required semantic operation or provenance does not match".into(),
            origin: Some(origin),
            related: vec![],
        }],
    }
}

fn require(
    type_id: TypeId,
    role: Role,
    member: Option<&str>,
    origin: OriginId,
    definitions: &[OperationFact<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let mut found = false;
    for definition in definitions {
        owner.unit()?;
        let actual = definition.type_id;
        let actual_role = definition.role;
        let actual_member = definition.member;
        if actual != type_id || actual_role != role {
            continue;
        }
        let same_member = match (actual_member, member) {
            (None, None) => true,
            (Some(actual), Some(expected)) => owner
                .compare_bytes(actual.as_bytes(), expected.as_bytes())?
                .is_eq(),
            _ => false,
        };
        if !same_member {
            continue;
        }
        if found {
            return owner.reject(rejected(origin, RenderRejectCode::GraphInvalid));
        }
        if definition.origin != origin {
            return owner.reject(rejected(origin, RenderRejectCode::ContractMismatch));
        }
        found = true;
    }
    if !found {
        return owner.reject(rejected(origin, RenderRejectCode::GraphInvalid));
    }
    Ok(())
}

/// Required public fields/cases and requested protocol entries cannot disappear
/// from both the independent definition table and the eventual emitted API.
pub(in crate::semantic::render::typescript) fn check(
    request: &TypeEmissionRequest,
    definitions: &[GeneratedBodyDefinitionV1<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    check_entries(
        request,
        definitions.len(),
        definitions.iter().map(|d| (d.entry, d.origin)),
        owner,
    )
}
pub(in crate::semantic::render::typescript) fn check_v2(
    request: &TypeEmissionRequest,
    definitions: &[crate::semantic::target_binding_plan::GeneratedBodyDefinitionV2<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    check_entries(
        request,
        definitions.len(),
        definitions.iter().map(|d| (d.entry, d.origin)),
        owner,
    )
}
fn check_entries<'a>(
    request: &TypeEmissionRequest,
    count: usize,
    definitions: impl Iterator<Item = (GeneratedBodyEntryV1<'a>, OriginId)>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    owner.admit_items(count as u64)?;
    let mut facts = Vec::new();
    if facts.try_reserve_exact(count).is_err() {
        return owner.reject(limit());
    }
    for (entry, origin) in definitions {
        owner.unit()?;
        match entry {
            GeneratedBodyEntryV1::TypeOperation {
                type_id,
                role,
                member,
            } => facts.push(OperationFact {
                type_id,
                role,
                member,
                origin,
            }),
            GeneratedBodyEntryV1::CodecOperation { type_id, role, .. } => {
                facts.push(OperationFact {
                    type_id,
                    role,
                    member: None,
                    origin,
                })
            }
            GeneratedBodyEntryV1::Binding { .. } => {}
        }
    }
    check_facts(request, &facts, owner)
}

/// Ordinary finalization checks actual emitted keys and symbol origins against
/// the same request-derived obligations as executable factory profiles.
#[cfg(test)]
pub(in crate::semantic::render::typescript) fn check_api(
    request: &TypeEmissionRequest,
    api: &TargetTypeApiV1,
    bindings: &[SymbolBindingV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    owner.admit_items(api.operations.len() as u64)?;
    let mut facts = Vec::new();
    if facts.try_reserve_exact(api.operations.len()).is_err() {
        return owner.reject(limit());
    }
    for operation in &api.operations {
        let mut origin = None;
        for binding in bindings {
            let matches = owner.with_wire(
                request,
                |k| k.equal(&binding.target, &operation.target),
                |_| invalid(),
            )?;
            if matches {
                if origin.is_some() {
                    return owner.reject(invalid());
                }
                origin = Some(binding.origin);
            }
        }
        let Some(origin) = origin else {
            return owner.reject(invalid());
        };
        facts.push(OperationFact {
            type_id: operation.type_id,
            role: operation.role,
            member: operation.member.as_deref(),
            origin,
        });
    }
    check_facts(request, &facts, owner)
}

fn invalid() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::GraphInvalid,
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}

fn check_facts(
    request: &TypeEmissionRequest,
    definitions: &[OperationFact<'_>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for node in &request.graph.nodes {
        owner.unit()?;
        if let Some(product) =
            super::super::operation_plan::builtin_product_constructor(&node.shape)
        {
            require(node.id, Role::Make, None, node.origin, definitions, owner)?;
            if let super::super::operation_plan::ConstructorArguments::Tuple(values) = product {
                for index in 0..values.len() {
                    let member = owner.with_wire(
                        request,
                        |k| super::super::operation_plan::tuple_member(index, k),
                        |_| limit(),
                    )?;
                    require(
                        node.id,
                        Role::Project,
                        Some(&member),
                        node.origin,
                        definitions,
                        owner,
                    )?;
                }
            }
        }
        for case in super::super::builtin_sums::required(&node.shape) {
            require(
                node.id,
                Role::CaseMake,
                Some(case),
                node.origin,
                definitions,
                owner,
            )?;
        }
        match &node.shape {
            TypeShape::Record { fields, .. } => {
                let mut public_make = true;
                for field in fields {
                    owner.unit()?;
                    public_make &= field.visibility == Visibility::Public;
                    if field.visibility != Visibility::Public {
                        continue;
                    }
                    require(
                        node.id,
                        Role::Project,
                        Some(&field.name),
                        field.origin,
                        definitions,
                        owner,
                    )?;
                    require(
                        node.id,
                        Role::Update,
                        Some(&field.name),
                        field.origin,
                        definitions,
                        owner,
                    )?;
                }
                if public_make {
                    require(node.id, Role::Make, None, node.origin, definitions, owner)?;
                }
            }
            TypeShape::Enum { cases, .. } => {
                for case in cases {
                    owner.unit()?;
                    if case.constructor_visibility == Visibility::Public {
                        require(
                            node.id,
                            Role::CaseMake,
                            Some(&case.name),
                            node.origin,
                            definitions,
                            owner,
                        )?;
                    }
                }
            }
            TypeShape::Union { cases, .. } => {
                for case in cases {
                    owner.unit()?;
                    let mut public_make = case.constructor_visibility == Visibility::Public;
                    for field in &case.fields {
                        owner.unit()?;
                        public_make &= field.visibility == Visibility::Public;
                    }
                    if public_make {
                        require(
                            node.id,
                            Role::CaseMake,
                            Some(&case.name),
                            node.origin,
                            definitions,
                            owner,
                        )?;
                    }
                }
            }
            _ => {}
        }
        for derive in &node.derives {
            owner.unit()?;
            let role = match derive.protocol.as_str() {
                "Eq" => Some(Role::Equal),
                "Hash" => Some(Role::HashInternal),
                "Ord" => Some(Role::Compare),
                "Debug" => Some(Role::Debug),
                // Eligibility does not silently create a named codec request.
                "StateData" | "Serializable" => None,
                _ => {
                    return owner.reject(rejected(node.origin, RenderRejectCode::ContractMismatch));
                }
            };
            if let Some(role) = role {
                require(node.id, role, None, node.origin, definitions, owner)?;
            }
        }
    }
    for node in &request.graph.nodes {
        owner.unit()?;
        let receiver = match node.shape {
            TypeShape::Map { key, .. } => Some(key),
            TypeShape::Set(element) => Some(element),
            _ => None,
        };
        if let Some(receiver) = receiver {
            let mut origin = None;
            for source in &request.graph.nodes {
                owner.unit()?;
                if source.id == receiver {
                    origin = Some(source.origin);
                }
            }
            let origin = origin.ok_or_else(|| SourceTypeRenderErrorV1::Rejected(invalid()))?;
            require(
                receiver,
                Role::HashInternal,
                None,
                origin,
                definitions,
                owner,
            )?;
        }
    }
    lifetimes::check(request, definitions, owner)?;
    owner.poll()
}

#[cfg(test)]
mod api_tests;
#[cfg(test)]
mod product_tests;
#[cfg(test)]
mod tests;

mod lifetimes;
