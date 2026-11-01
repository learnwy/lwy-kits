//! API metadata adopts semantic signatures with a funded recursive cleanup owner.
use super::super::{
    names::{self, GraphName},
    operation_plan,
};
mod naming;
use super::{model::rejected, visibility};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::EmittedSymbol,
    target_resource::{
        PreparedTargetTypeViewV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
        closed_wire::*,
    },
    target_types::*,
};
use naming::Naming;

pub(super) struct ApiPlan {
    api: Option<TargetTypeApiV1>,
    cleanup: Cleanup,
}
impl Drop for ApiPlan {
    fn drop(&mut self) {
        self.api.take().discard(&mut self.cleanup);
    }
}
impl ApiPlan {
    pub(super) fn read(&self) -> &TargetTypeApiV1 {
        self.api.as_ref().expect("live semantic API plan")
    }
}

/// Direct-construction stage; the outer planner still joins the remaining
/// lifecycle, protocol, codec, runtime and opaque operations before admission.
pub(super) fn constructors(
    view: &PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan, SourceTypeRenderErrorV1> {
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
pub(super) fn products(
    view: &PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan, SourceTypeRenderErrorV1> {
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
pub(super) fn values(
    view: &PreparedTargetTypeViewV1,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan, SourceTypeRenderErrorV1> {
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
    emit(&entries, Naming::Semantic, options, graph, owner)
}

fn emit(
    entries: &[operation_plan::PlannedOperation<'_>],
    naming: Naming<'_>,
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ApiPlan, SourceTypeRenderErrorV1> {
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
