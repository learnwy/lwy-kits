//! Positional representation issuers are derived from the actual image recipe.
use super::super::super::{
    representation::scalar_storage, scalar_image::primitive_method,
    signature_plan::ReferencePlan as R,
};
use super::{
    model::*,
    shapes::{self, Shape, rejected},
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{
        ResourceTypeShapeV1 as S, SourceTargetWorkV1, TargetResourceReadErrorV1 as E,
    },
    target_types::*,
};
pub(in crate::semantic::render::typescript) fn bindings<'a>(
    inputs: NativeMemberInputs<'a>,
    recipe: NativeRecipe<'a>,
    receiver: TypeId,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<&'a TargetHelperBindingV1>, SourceTypeRenderErrorV1> {
    let mut refs = [R::Graph(receiver); 3];
    let count = match recipe {
        NativeRecipe::Hash { hasher, unit, .. } => {
            refs[1] = R::Supplied(hasher);
            refs[2] = unit;
            3
        }
        NativeRecipe::Compare { order } => {
            refs[2] = order;
            3
        }
        NativeRecipe::Debug { limits, result, .. } => {
            refs[1] = limits;
            refs[2] = result;
            3
        }
        NativeRecipe::OptionalProject { result, .. }
        | NativeRecipe::ResultProject { result, .. } => {
            refs[1] = result;
            2
        }
        NativeRecipe::Tag { ordinal } => {
            refs[1] = ordinal;
            2
        }
    };
    w.admit_items(count as u64)?;
    let mut result = Vec::new();
    if result.try_reserve_exact(count).is_err() {
        return w.reject(rejected(E::Limit));
    }
    for (index, reference) in refs[..count].iter().enumerate() {
        w.unit()?;
        if let NativeRecipe::Hash { issuer, .. } = recipe {
            if index == 1 {
                result.push(issuer);
                continue;
            }
        }
        let native = if index == count - 1 {
            match recipe {
                NativeRecipe::OptionalProject { issuer, .. }
                | NativeRecipe::ResultProject { issuer, .. } => Some(issuer),
                _ => None,
            }
        } else {
            None
        };
        if let Some(issuer) = native {
            result.push(issuer);
            continue;
        }
        let method = match shapes::shape(*reference, inputs, w)? {
            Shape::Graph(TypeShape::Scalar(kind)) | Shape::Library(S::Scalar(kind)) => {
                primitive_method(&scalar_storage(*kind))
            }
            Shape::Graph(TypeShape::Record { .. }) | Shape::Library(S::Record { .. }) => "record",
            Shape::Graph(TypeShape::Enum { .. } | TypeShape::Union { .. })
            | Shape::Library(S::Enum { .. } | S::Union { .. }) => "nominalSum",
            Shape::Graph(TypeShape::Result { .. }) | Shape::Library(S::Result { .. }) => "result",
            Shape::Graph(
                TypeShape::Option(_) | TypeShape::Nullable(_) | TypeShape::Presence(_),
            )
            | Shape::Library(S::Option(_) | S::Nullable(_) | S::Presence(_)) => "absence",
            Shape::Graph(TypeShape::Newtype { .. }) | Shape::Library(S::Newtype { .. }) => {
                "newtype"
            }
            Shape::Graph(TypeShape::Tuple(_)) | Shape::Library(S::Tuple(_)) => "tuple",
            Shape::Graph(TypeShape::Array { .. }) | Shape::Library(S::Array { .. }) => "array",
            Shape::Graph(TypeShape::List(_)) | Shape::Library(S::List(_)) => "list",
            Shape::Graph(TypeShape::Map { .. }) | Shape::Library(S::Map { .. }) => "map",
            Shape::Graph(TypeShape::Set(_)) | Shape::Library(S::Set(_)) => "set",
            Shape::Graph(TypeShape::Range(_)) | Shape::Library(S::Range(_)) => "range",
            _ => return w.reject(rejected(E::ProjectionMismatch)),
        };
        result.push(super::contract::helper(
            inputs,
            "GeneratedModuleBinderV1",
            method,
            w,
        )?);
    }
    Ok(result)
}
pub(in crate::semantic::render::typescript) fn check(
    plan: &NativeMemberPlan<'_>,
    adapter: GeneratedBodyAdapterInputV1<'_>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let signature = plan.signature.read();
    if adapter.representations.len() != plan.representations.len() {
        return w.reject(rejected(E::ProjectionMismatch));
    }
    for (index, (actual, expected)) in adapter
        .representations
        .iter()
        .zip(&plan.representations)
        .enumerate()
    {
        let revision = match plan.recipe {
            NativeRecipe::Hash {
                representation_contract,
                ..
            } if index == 1 => representation_contract,
            _ => &expected.contract,
        };
        w.with_wire(w.request(),|k|{
   if !k.equal(actual.binding,*expected)?||!k.equal(actual.revision,revision)?{return Err(E::HelperMismatch);}
   let valid=if let Some(parameter)=signature.parameters.get(index){
    matches!(actual.value,GeneratedBodyValueV1::TypeParameter(value) if k.equal(value,parameter)?)
   }else{
    matches!(actual.value,GeneratedBodyValueV1::TypeReturn{r#type,ownership} if ownership==signature.return_ownership&&k.equal(r#type,&signature.returns)?)
   };
   if !valid{return Err(E::ProjectionMismatch);}Ok(())
  },rejected)?;
    }
    Ok(())
}
