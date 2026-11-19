//! One typed native recipe supplies both ordinary and executable operation signatures.
use super::super::super::{actual_signature, signature_plan::*};
use super::{
    model::*,
    references,
    shapes::{self, Shape, rejected},
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        ResourceTypeShapeV1 as S, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::*,
};

use super::contract::{helper, source_contract};

pub(in crate::semantic::render::typescript) fn derive<'a>(
    inputs: NativeMemberInputs<'a>,
    receiver: TypeId,
    role: ValueOperationRoleV1,
    member: Option<&str>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<NativeMemberPlan<'a>>, SourceTypeRenderErrorV1> {
    owner.check(inputs.request, None)?;
    if role == ValueOperationRoleV1::HashInternal {
        return super::hash::derive(inputs, receiver, member, owner).map(Some);
    }
    let mut node = None;
    for candidate in &inputs.request.graph.nodes {
        owner.unit()?;
        if candidate.id == receiver {
            node = Some(candidate);
        }
    }
    let node =
        node.ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::MissingReference)))?;
    use ValueOperationRoleV1 as V;
    let selection = match (role, &node.shape) {
        (V::Compare, _) => Some(("SourceOrderBindingsV1", "compare")),
        (V::Debug, _) => Some(("SourceDebugBindingsV1", "debug")),
        (V::Project, TypeShape::Option(_) | TypeShape::Nullable(_) | TypeShape::Presence(_)) => {
            Some(("AbsenceBindingsV1", "project"))
        }
        (V::Project, TypeShape::Result { .. }) => Some(("StoredResultBindingsV1", "project")),
        (V::Project, TypeShape::Enum { .. } | TypeShape::Union { .. }) => {
            Some(("GeneratedModuleBinderV1", "caseIndex"))
        }
        _ => None,
    };
    let Some((class, name)) = selection else {
        return Ok(None);
    };
    if member.is_some() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let selected = helper(inputs, class, name, owner)?;
    let source = source_contract(inputs, role, selected, owner)?;
    let result = references::source(&source.returns, inputs, owner)?;
    let count = if matches!(role, V::Compare | V::Debug) {
        2
    } else {
        1
    };
    if selected.declaration.parameters.len() != count
        || selected.declaration.return_ownership != ReturnOwnership::Value
        || selected
            .declaration
            .parameters
            .iter()
            .any(|parameter| parameter.ownership != Ownership::Borrow)
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    if source.parameters.len() != count
        || source.return_ownership != ReturnOwnership::Value
        || source
            .parameters
            .iter()
            .any(|p| p.ownership != Ownership::Borrow)
    {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    super::contract::receiver(&selected.declaration, receiver, count, role, inputs, owner)?;
    super::contract::receiver(source, receiver, count, role, inputs, owner)?;
    owner.admit_items(count as u64)?;
    let mut parameters = Vec::new();
    if parameters.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    parameters.push(ParameterPlan {
        reference: ReferencePlan::Graph(receiver),
        ownership: Ownership::Borrow,
    });
    let recipe = match (role, &node.shape) {
        (V::Compare, _) => {
            shapes::named_cases(result, &["less", "equal", "greater"], inputs, owner)?;
            parameters.push(ParameterPlan {
                reference: ReferencePlan::Graph(receiver),
                ownership: Ownership::Borrow,
            });
            NativeRecipe::Compare { order: result }
        }
        (V::Debug, _) => {
            let limits = references::source(&source.parameters[1].ty, inputs, owner)?;
            shapes::limits(limits, inputs, owner)?;
            let (text, error) = shapes::result(result, inputs, owner)?;
            if !shapes::scalar(text, ScalarKind::String, inputs, owner)? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            shapes::named_cases(error, &["limit"], inputs, owner)?;
            parameters.push(ParameterPlan {
                reference: limits,
                ownership: Ownership::Borrow,
            });
            NativeRecipe::Debug {
                limits,
                text,
                error,
                result,
            }
        }
        (
            V::Project,
            TypeShape::Option(child) | TypeShape::Nullable(child) | TypeShape::Presence(child),
        ) => {
            let Shape::Library(S::Option(actual)) = shapes::shape(result, inputs, owner)? else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            let child = ReferencePlan::Graph(*child);
            let actual = shapes::definition(*actual, inputs, owner)?;
            if !references::same(actual, child, owner)? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            let issuer = helper(inputs, "GeneratedModuleBinderV1", "optionalResult", owner)?;
            let issued = references::source(&issuer.declaration.returns, inputs, owner)?;
            if !references::same(issued, result, owner)? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            NativeRecipe::OptionalProject {
                child,
                result,
                issuer,
            }
        }
        (V::Project, TypeShape::Result { ok, error }) => {
            if !matches!(
                shapes::shape(result, inputs, owner)?,
                Shape::Library(S::Result { .. })
            ) {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            let (value, failure) = shapes::result(result, inputs, owner)?;
            if !references::same(value, ReferencePlan::Graph(*ok), owner)?
                || !references::same(failure, ReferencePlan::Graph(*error), owner)?
            {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            let issuer = helper(inputs, "GeneratedModuleBinderV1", "hostResult", owner)?;
            let issued = references::source(&issuer.declaration.returns, inputs, owner)?;
            if !references::same(issued, result, owner)? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            NativeRecipe::ResultProject {
                value,
                error: failure,
                result,
                issuer,
            }
        }
        (V::Project, TypeShape::Enum { .. } | TypeShape::Union { .. }) => {
            if !shapes::scalar(result, ScalarKind::UInt32, inputs, owner)? {
                return owner.reject(rejected(E::ProjectionMismatch));
            }
            NativeRecipe::Tag { ordinal: result }
        }
        _ => unreachable!("closed selected native member"),
    };
    let signature = actual_signature::materialize_plan(
        &SignaturePlan {
            parameters,
            returns: result,
            return_ownership: ReturnOwnership::Value,
        },
        owner,
    )?;
    let representations = super::representations::bindings(inputs, recipe, receiver, owner)?;
    Ok(Some(NativeMemberPlan {
        receiver,
        helper: selected,
        recipe,
        signature,
        representations,
    }))
}
