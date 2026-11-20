//! API metadata adopts semantic signatures with a funded recursive cleanup owner.
use super::super::super::{
    names::{self, GraphName},
    operation_plan,
};
mod naming;
use super::visibility;
use crate::semantic::render::typescript::package::core::model::rejected;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::EmittedSymbol,
    target_resource::{
        PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
        wire::closed_wire::*,
    },
    target_types::*,
};
use naming::Naming;

pub(in crate::semantic::render::typescript::package) struct ApiPlan<'a> {
    native: Vec<super::super::super::native_members::NativeMemberPlan<'a>>,
    api: Option<TargetTypeApiV1>,
    cleanup: Cleanup,
}
impl Drop for ApiPlan<'_> {
    fn drop(&mut self) {
        self.api.take().discard(&mut self.cleanup);
    }
}
impl<'a> ApiPlan<'a> {
    pub(in crate::semantic::render::typescript::package) fn native(
        &self,
    ) -> &[super::super::super::native_members::NativeMemberPlan<'a>] {
        &self.native
    }
    pub(in crate::semantic::render::typescript::package) fn read(&self) -> &TargetTypeApiV1 {
        self.api.as_ref().expect("live semantic API plan")
    }
}

/// Direct-construction stage; the outer planner still joins the remaining
/// lifecycle, protocol, codec, runtime and opaque operations before admission.
pub(in crate::semantic::render::typescript::package) fn constructors(
    view: &PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan<'static>, SourceTypeRenderErrorV1> {
    let entries = operation_plan::constructors(view, owner)?;
    emit(
        &entries,
        Naming::Indexed("lwyConstructor"),
        options,
        graph,
        owner,
    )
}

/// Product stage retains private members for defining-module composition.
pub(in crate::semantic::render::typescript::package) fn products(
    view: &PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan<'static>, SourceTypeRenderErrorV1> {
    let mut entries = operation_plan::constructors(view, owner)?;
    let members = operation_plan::members(view, owner)?;
    owner.admit_items(members.len() as u64)?;
    if entries.try_reserve_exact(members.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for member in members {
        owner.unit()?;
        entries.push(member);
    }
    emit(
        &entries,
        Naming::Indexed("lwyOperation"),
        options,
        graph,
        owner,
    )
}

/// Value operations are independently derived before target naming or admission.
pub(in crate::semantic::render::typescript::package) fn values<'a>(
    view: &'a PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    native: super::super::super::native_members::NativeMemberInputs<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan<'a>, SourceTypeRenderErrorV1> {
    let mut entries = operation_plan::constructors(view, owner)?;
    for stage in [
        operation_plan::members(view, owner)?,
        operation_plan::lifecycle(view, owner)?,
        operation_plan::equality(view, owner)?,
    ] {
        owner.admit_items(stage.len() as u64)?;
        if entries.try_reserve_exact(stage.len()).is_err() {
            return owner.reject(rejected(E::Limit));
        }
        for entry in stage {
            owner.unit()?;
            entries.push(entry);
        }
    }
    let native = native_entries(native, &mut entries, owner)?;
    let mut result = emit(&entries, Naming::Semantic, options, graph, owner)?;
    result.native = native;
    Ok(result)
}

fn emit<'a>(
    entries: &[operation_plan::PlannedOperation<'_>],
    naming: Naming<'_>,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan<'a>, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut capacity = 0usize;
            for entry in entries {
                k.unit()?;
                capacity = capacity
                    .checked_add(k.key(entry.signature.read())?.len())
                    .ok_or(E::Limit)?;
            }
            let capacity = capacity.checked_mul(2).ok_or(E::Limit)?;
            k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            let mut result = ApiPlan {
                native: vec![],
                api: None,
                cleanup: Cleanup::new(capacity)?,
            };
            result.api = Some(TargetTypeApiV1 {
                schema: names::own_text("lwy.target-type-api", k)?,
                major: 1,
                minor: 0,
                dialect: k.copy(&request.dialect)?,
                operations: vec![],
                frames: vec![],
                requirements: vec![],
            });
            let api = result.api.as_mut().expect("initialized API plan");
            k.admit_items(entries.len() as u64).map_err(|_| E::Limit)?;
            api.operations
                .try_reserve_exact(entries.len())
                .map_err(|_| E::Limit)?;
            for (index, entry) in entries.iter().enumerate() {
                k.unit()?;
                let id = entry.source.node.id;
                let name = k
                    .find(graph, &id, |name| &name.id)?
                    .ok_or(E::MissingReference)?;
                let local = naming.name(index, name, &entry.source, k)?;
                if local.len() > options.package.symbol_limit as usize {
                    return Err(E::Limit);
                }
                let target = EmittedSymbol {
                    module: k.copy(&name.module)?,
                    name: local,
                    artifact: k.copy(&name.artifact)?,
                };
                let role = entry.source.role;
                let member = match entry.source.member.as_deref() {
                    Some(member) => Some(names::own_text(member, k)?),
                    None => None,
                };
                let visibility =
                    visibility::operation(request, id, role, entry.source.member.as_deref(), k)?;
                let actual = entry.signature.read();
                k.admit_items(actual.parameters.len() as u64)
                    .map_err(|_| E::Limit)?;
                let mut ownership = Vec::new();
                ownership
                    .try_reserve_exact(actual.parameters.len())
                    .map_err(|_| E::Limit)?;
                for parameter in &actual.parameters {
                    k.unit()?;
                    ownership.push(parameter.ownership);
                }
                let return_ownership = actual.return_ownership;
                // Recursive copying is last; the preallocated vector immediately
                // adopts it under the already funded API cleanup guard.
                let signature = k.copy(actual)?;
                api.operations.push(TypeOperationV1 {
                    type_id: id,
                    role,
                    member,
                    target,
                    signature,
                    visibility,
                    ownership,
                    return_ownership,
                });
            }
            Ok(result)
        },
        rejected,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod product_tests;
#[cfg(test)]
mod value_tests;
#[cfg(test)]
mod scalar_tests;

fn native_entries<'a>(
    inputs: super::super::super::native_members::NativeMemberInputs<'a>,
    entries: &mut Vec<operation_plan::PlannedOperation<'a>>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<super::super::super::native_members::NativeMemberPlan<'a>>, SourceTypeRenderErrorV1>
{
    use crate::semantic::graph::TypeShape as S;
    use crate::semantic::target_types::ValueOperationRoleV1 as V;
    let mut native = Vec::new();
    for node in &inputs.request.graph.nodes {
        owner.unit()?;
        for role in [V::HashInternal, V::Compare, V::Debug, V::Project] {
            let required = match role {
                V::HashInternal | V::Compare | V::Debug => {
                    let mut found = false;
                    for derive in &node.derives {
                        found |= owner
                            .compare_bytes(
                                derive.protocol.as_bytes(),
                                match role {
                                    V::HashInternal => b"Hash",
                                    V::Compare => b"Ord",
                                    _ => b"Debug",
                                },
                            )?
                            .is_eq();
                    }
                    if role == V::HashInternal {
                        for collection in &inputs.request.graph.nodes {
                            owner.unit()?;
                            found |= matches!(collection.shape,S::Map {key,..} if key==node.id)
                                || matches!(collection.shape,S::Set(element) if element==node.id);
                        }
                    }
                    found
                }
                V::Project => matches!(
                    node.shape,
                    S::Option(_)
                        | S::Nullable(_)
                        | S::Presence(_)
                        | S::Result { .. }
                        | S::Enum { .. }
                        | S::Union { .. }
                ),
                _ => unreachable!("fixed ordinary native role"),
            };
            if !required {
                continue;
            }
            let Some(plan) =
                super::super::super::native_members::derive(inputs, node.id, role, None, owner)?
            else {
                return owner.reject(rejected(E::MissingReference));
            };
            owner.admit_items(1)?;
            if entries.try_reserve_exact(1).is_err() {
                return owner.reject(rejected(E::Limit));
            }
            entries.push(operation_plan::PlannedOperation {
                source: operation_plan::OperationSource {
                    node,
                    role,
                    member: None,
                },
                signature: super::super::super::actual_signature::materialize(
                    &super::super::super::role_ir::type_operation_ir(plan.signature.read(), owner)?,
                    owner,
                )?,
            });
            owner.admit_items(1)?;
            if native.try_reserve_exact(1).is_err() {
                return owner.reject(rejected(E::Limit));
            }
            native.push(plan);
        }
    }
    Ok(native)
}
