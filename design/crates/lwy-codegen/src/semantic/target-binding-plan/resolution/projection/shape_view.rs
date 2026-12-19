//! Borrowed views over all graph and support shapes, with bounded edge admission.
use super::semantic_inputs::SemanticInputs;
use super::*;
use crate::semantic::target_resource::ProjectedTypeShapeV1 as P;
use crate::semantic::target_resource::{DefinitionBodyV1, DefinitionIdV1};
use TypeShape as G;
#[derive(Clone, Copy)]
pub(super) enum Ref<'a> {
    Graph(TypeId),
    Definition(DefinitionIdV1),
    Target(&'a TargetTypeRefV1),
}
pub(super) enum Kind<'a> {
    Scalar(ScalarKind),
    Tuple,
    Nominal(&'a RenderSymbolId, &'a [u64], &'a [NominalArgumentV1]),
    Builtin(BindingConstructorKindV1, Option<u64>, Option<CodecProfile>),
    Callable(
        CallMode,
        Vec<Ownership>,
        ReturnOwnership,
        &'a [OperationRef],
    ),
    Resource(&'a RenderSymbolId),
}
pub(super) struct Shape<'a> {
    pub(super) kind: Kind<'a>,
    pub(super) args: Vec<Ref<'a>>,
    pub(super) all: Vec<Ref<'a>>,
}
fn refs<'a>(
    values: impl IntoIterator<Item = Ref<'a>>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Ref<'a>>, E> {
    let mut result = Vec::new();
    for value in values {
        k.unit()?;
        if result.len() == result.capacity() {
            for _ in &result {
                k.unit()?;
            }
        }
        result.try_reserve(1).map_err(|_| R::Limit)?;
        result.push(value);
    }
    Ok(result)
}
fn push<'a>(values: &mut Vec<Ref<'a>>, value: Ref<'a>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    k.unit()?;
    if values.len() == values.capacity() {
        for _ in values.iter() {
            k.unit()?;
        }
    }
    values.try_reserve(1).map_err(|_| R::Limit)?;
    values.push(value);
    Ok(())
}
macro_rules! shape_view {
    ($shape:expr,$ty:ident,$lift:expr,$k:expr) => {{
        let k = $k;
        let lift = $lift;
        let (kind, args, extra) = match $shape {
            $ty::Scalar(kind) => (Kind::Scalar(*kind), Vec::new(), Vec::new()),
            $ty::Tuple(values) => (
                Kind::Tuple,
                refs(values.iter().map(|r| lift(*r)), k)?,
                Vec::new(),
            ),
            $ty::Array { element, length } => (
                Kind::Builtin(BindingConstructorKindV1::Array, Some(*length), None),
                refs([lift(*element)], k)?,
                Vec::new(),
            ),
            $ty::List(value) => (
                Kind::Builtin(BindingConstructorKindV1::List, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Map { key, value } => (
                Kind::Builtin(BindingConstructorKindV1::Map, None, None),
                refs([lift(*key), lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Set(value) => (
                Kind::Builtin(BindingConstructorKindV1::Set, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Option(value) => (
                Kind::Builtin(BindingConstructorKindV1::Option, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Nullable(value) => (
                Kind::Builtin(BindingConstructorKindV1::Nullable, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Presence(value) => (
                Kind::Builtin(BindingConstructorKindV1::Presence, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Result { ok, error } => (
                Kind::Builtin(BindingConstructorKindV1::Result, None, None),
                refs([lift(*ok), lift(*error)], k)?,
                Vec::new(),
            ),
            $ty::Outcome { success, error } => (
                Kind::Builtin(BindingConstructorKindV1::Outcome, None, None),
                refs([lift(*success), lift(*error)], k)?,
                Vec::new(),
            ),
            $ty::Range(value) => (
                Kind::Builtin(BindingConstructorKindV1::Range, None, None),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::Task { success, error } => (
                Kind::Builtin(BindingConstructorKindV1::Task, None, None),
                refs([lift(*success), lift(*error)], k)?,
                Vec::new(),
            ),
            $ty::Stream { element, error } => (
                Kind::Builtin(BindingConstructorKindV1::Stream, None, None),
                refs([lift(*element), lift(*error)], k)?,
                Vec::new(),
            ),
            $ty::Codec { value, profile } => (
                Kind::Builtin(BindingConstructorKindV1::Codec, None, Some(*profile)),
                refs([lift(*value)], k)?,
                Vec::new(),
            ),
            $ty::RuntimeToken { kind, resource } => (
                Kind::Builtin(BindingConstructorKindV1::RuntimeToken(*kind), None, None),
                refs(resource.iter().map(|r| lift(*r)), k)?,
                Vec::new(),
            ),
            $ty::Resource(symbol) => (Kind::Resource(symbol), Vec::new(), Vec::new()),
            $ty::Callable(call) => {
                let mut ownership = Vec::new();
                ownership
                    .try_reserve_exact(call.parameters.len())
                    .map_err(|_| R::Limit)?;
                let mut args = Vec::new();
                for p in &call.parameters {
                    push(&mut args, lift(p.ty), k)?;
                    k.unit()?;
                    ownership.push(p.ownership);
                }
                push(&mut args, lift(call.returns), k)?;
                (
                    Kind::Callable(call.mode, ownership, call.return_ownership, &call.effects),
                    args,
                    Vec::new(),
                )
            }
            $ty::Record { identity, fields } => {
                let extra = refs(fields.iter().map(|f| lift(f.ty)), k)?;
                (
                    Kind::Nominal(
                        &identity.declaration,
                        &identity.const_arguments,
                        &identity.argument_order,
                    ),
                    refs(identity.type_arguments.iter().map(|r| lift(*r)), k)?,
                    extra,
                )
            }
            $ty::Enum { identity, .. } => (
                Kind::Nominal(
                    &identity.declaration,
                    &identity.const_arguments,
                    &identity.argument_order,
                ),
                refs(identity.type_arguments.iter().map(|r| lift(*r)), k)?,
                Vec::new(),
            ),
            $ty::Union {
                identity, cases, ..
            } => {
                let mut extra = Vec::new();
                for case in cases {
                    k.unit()?;
                    for f in &case.fields {
                        push(&mut extra, lift(f.ty), k)?;
                    }
                }
                (
                    Kind::Nominal(
                        &identity.declaration,
                        &identity.const_arguments,
                        &identity.argument_order,
                    ),
                    refs(identity.type_arguments.iter().map(|r| lift(*r)), k)?,
                    extra,
                )
            }
            $ty::Newtype {
                identity,
                underlying,
            } => (
                Kind::Nominal(
                    &identity.declaration,
                    &identity.const_arguments,
                    &identity.argument_order,
                ),
                refs(identity.type_arguments.iter().map(|r| lift(*r)), k)?,
                refs([lift(*underlying)], k)?,
            ),
            $ty::LibraryOpaque {
                identity,
                arguments,
                ..
            } => (
                Kind::Nominal(
                    &identity.declaration,
                    &identity.const_arguments,
                    &identity.argument_order,
                ),
                refs(identity.type_arguments.iter().map(|r| lift(*r)), k)?,
                refs(arguments.iter().map(|r| lift(*r)), k)?,
            ),
        };
        let mut all = refs(args.iter().copied(), k)?;
        for r in extra {
            push(&mut all, r, k)?;
        }
        Shape { kind, args, all }
    }};
}
pub(super) fn definition(
    reference: Ref<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<DefinitionIdV1, E> {
    let r = &inputs.view;
    match reference {
        Ref::Definition(id) => Ok(id),
        Ref::Graph(id) => Ok(k
            .find(r.type_map, &id, |m| &m.type_id)?
            .ok_or(R::MissingReference)?
            .definition),
        Ref::Target(TargetTypeRefV1::Graph(id)) => definition(Ref::Graph(*id), inputs, k),
        Ref::Target(reference) => {
            for d in r.definitions {
                k.unit()?;
                if let DefinitionBodyV1::LibraryInstance {
                    reference: actual, ..
                }
                | DefinitionBodyV1::InternalHasherBorrow {
                    reference: actual, ..
                } = &d.body
                {
                    if k.equal(reference, actual)? {
                        return Ok(d.id);
                    }
                }
            }
            Err(R::MissingReference.into())
        }
    }
}
pub(super) fn shape<'a>(
    reference: Ref<'a>,
    inputs: &SemanticInputs<'a>,
    k: &mut Kernel<'_, '_>,
) -> Result<Shape<'a>, E> {
    let id = definition(reference, inputs, k)?;
    let r = &inputs.view;
    let d = r
        .definitions
        .get(id.0 as usize)
        .ok_or(R::MissingReference)?;
    k.unit()?;
    match &d.body {
        DefinitionBodyV1::InternalHasherBorrow { .. } => Err(R::GraphInvalid.into()),
        DefinitionBodyV1::RequestNode { type_id } => {
            let node = k
                .find(&r.request.graph.nodes, type_id, |n| &n.id)?
                .ok_or(R::MissingReference)?;
            Ok(shape_view!(&node.shape, G, Ref::Graph, k))
        }
        DefinitionBodyV1::LibraryInstance { shape, .. } => {
            Ok(shape_view!(shape, P, Ref::Definition, k))
        }
    }
}
