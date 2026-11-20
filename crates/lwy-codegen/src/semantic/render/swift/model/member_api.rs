//! Receiver-owned public member entries, with exact Graph/Library result references.
use super::{
    names,
    text::{self, Text},
    value::*,
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    symbol::*,
    target_resource::{
        SupportTypeDefinitionV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
    target_types::*,
};
mod source;
pub(in crate::semantic::render::swift) use source::emit;
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum Body {
    Project { case: Option<usize>, index: usize },
    ProductProject(usize),
    PairProject(usize),
    Update { case: Option<usize>, index: usize },
    Matches(usize),
    Validate,
}
pub(in crate::semantic::render::swift) struct Entry {
    pub operation: TypeOperationV1,
    pub body: Body,
    pub origin: OriginId,
}

pub(in crate::semantic::render::swift) fn plan(
    request: &TypeEmissionRequest,
    support: &[SupportTypeDefinitionV1],
    module: &str,
    artifact: &str,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Entry>, E> {
    let model = Model::new(request, support, k)?;
    let mut entries = Vec::new();
    for graph in &request.graph.nodes {
        k.unit()?;
        let node = model.get(Id::Graph(graph.id), k)?;
        let product = match node.shape {
            Shape::Tuple(fields) if !fields.is_empty() => Some(fields),
            _ => None,
        };
        if node.shape.identity().is_none() && product.is_none() {
            continue;
        }
        let mut add = |body: Body,
                       role,
                       member,
                       returns,
                       parameters: Vec<TargetTypeRefV1>,
                       origin,
                       visibility,
                       return_ownership,
                       suffix: &str,
                       k: &mut Kernel<'_, '_>|
         -> Result<(), E> {
            let name = names::operation(graph.id, suffix, limit, k)?;
            k.admit_items(1)?;
            entries.try_reserve(1).map_err(|_| E::Limit)?;
            let mut signature_parameters = Vec::new();
            k.admit_items(parameters.len() as u64)?;
            signature_parameters
                .try_reserve_exact(parameters.len())
                .map_err(|_| E::Limit)?;
            for reference in parameters {
                k.unit()?;
                signature_parameters.push(TargetParameterV1 {
                    r#type: reference,
                    ownership: Ownership::Borrow,
                });
            }
            let mut ownership = Vec::new();
            ownership
                .try_reserve_exact(signature_parameters.len())
                .map_err(|_| E::Limit)?;
            for _ in &signature_parameters {
                k.unit()?;
                ownership.push(Ownership::Borrow);
            }
            entries.push(Entry {
                body,
                origin,
                operation: TypeOperationV1 {
                    type_id: graph.id,
                    role,
                    member,
                    target: EmittedSymbol {
                        module: vec![text::string(k, |out, k| out.push(module, k))?],
                        name,
                        artifact: text::string(k, |out, k| out.push(artifact, k))?,
                    },
                    signature: ConcreteTargetSignatureV1 {
                        context: TargetContextV1::None,
                        parameters: signature_parameters,
                        returns,
                        return_ownership,
                        convention: TargetConventionV1::Leaf,
                    },
                    visibility,
                    ownership,
                    return_ownership,
                },
            });
            Ok(())
        };
        if let Some(fields) = product {
            for (index, field) in fields.iter().enumerate() {
                k.unit()?;
                let shape = model.get(model.resolve(field, k)?, k)?.shape;
                let pair = fields.len() == 2;
                if matches!(shape, Shape::Scalar(ScalarKind::Never))
                    || pair && !matches!(shape, Shape::Callable(_))
                {
                    continue;
                }
                let member = text::string(k, |out, k| out.unsigned(index as u64, k))?;
                let suffix = text::string(k, |out, k| {
                    out.push("project_t", k)?;
                    out.unsigned(index as u64, k)
                })?;
                add(
                    if pair {
                        Body::PairProject(index)
                    } else {
                        Body::ProductProject(index)
                    },
                    ValueOperationRoleV1::Project,
                    Some(member),
                    reference(&model, field, k)?,
                    vec![TargetTypeRefV1::Graph(graph.id)],
                    node.origin,
                    TargetVisibilityV1::Public,
                    if owned(&model, field, false, k)? {
                        ReturnOwnership::Owned
                    } else {
                        ReturnOwnership::Value
                    },
                    &suffix,
                    k,
                )?;
            }
            continue;
        }
        let boolean = scalar_reference(&model, ScalarKind::Bool, k)?.ok_or(E::MissingReference)?;
        node_fields(node, |case, index, field, member| {
            let field_reference = field_reference(&model, field, k)?;
            for update in [false, true] {
                let role = if update {
                    ValueOperationRoleV1::Update
                } else {
                    ValueOperationRoleV1::Project
                };
                let suffix = text::string(k, |out, k| {
                    out.push(if update { "update" } else { "project" }, k)?;
                    if let Some(case) = case {
                        out.push("_c", k)?;
                        out.unsigned(case as u64, k)?;
                    }
                    out.push("_f", k)?;
                    out.unsigned(index as u64, k)
                })?;
                let mut parameters = vec![TargetTypeRefV1::Graph(graph.id)];
                if update {
                    parameters.push(k.copy(&field_reference)?);
                }
                let returns = if update {
                    TargetTypeRefV1::Graph(graph.id)
                } else {
                    k.copy(&field_reference)?
                };
                let return_ownership = if update || owned(&model, field.ty, field.optional, k)? {
                    ReturnOwnership::Owned
                } else {
                    ReturnOwnership::Value
                };
                add(
                    if update {
                        Body::Update { case, index }
                    } else {
                        Body::Project { case, index }
                    },
                    role,
                    match member {
                        Some((case, field)) => Some(text::string(k, |out, k| {
                            out.push(case, k)?;
                            out.push(".", k)?;
                            out.push(field, k)
                        })?),
                        None if matches!(node.shape, Shape::Newtype { .. }) => None,
                        None => Some(text::string(k, |out, k| out.push(field.name, k))?),
                    },
                    returns,
                    parameters,
                    field.origin,
                    visibility(field.visibility),
                    return_ownership,
                    &suffix,
                    k,
                )?;
            }
            Ok(())
        })?;
        node_cases(node, |index, name| {
            let suffix = text::string(k, |out, k| {
                out.push("match_c", k)?;
                out.unsigned(index as u64, k)
            })?;
            add(
                Body::Matches(index),
                ValueOperationRoleV1::MatchView,
                Some(text::string(k, |out, k| out.push(name, k))?),
                k.copy(&boolean)?,
                vec![TargetTypeRefV1::Graph(graph.id)],
                node.origin,
                TargetVisibilityV1::Public,
                ReturnOwnership::Value,
                &suffix,
                k,
            )
        })?;
        add(
            Body::Validate,
            ValueOperationRoleV1::Validate,
            None,
            boolean,
            vec![TargetTypeRefV1::Graph(graph.id)],
            node.origin,
            TargetVisibilityV1::Public,
            ReturnOwnership::Value,
            "validate",
            k,
        )?;
    }
    Ok(entries)
}
fn visibility(v: Visibility) -> TargetVisibilityV1 {
    if v == Visibility::Public {
        TargetVisibilityV1::Public
    } else {
        TargetVisibilityV1::OwnerModule
    }
}
fn reference(
    _model: &Model<'_>,
    value: Reference<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetTypeRefV1, E> {
    match value {
        Reference::Graph(id) => Ok(TargetTypeRefV1::Graph(id)),
        Reference::Supplied(reference) => k.copy(reference),
    }
}
pub(in crate::semantic::render::swift) fn scalar_reference(
    model: &Model<'_>,
    kind: ScalarKind,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<TargetTypeRefV1>, E> {
    for node in &model.request.graph.nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Scalar(actual) if actual == kind) {
            return Ok(Some(TargetTypeRefV1::Graph(node.id)));
        }
    }
    super::support::scalar_reference(kind, model.support, k)
}
pub(in crate::semantic::render::swift) fn field_reference(
    model: &Model<'_>,
    field: Field<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetTypeRefV1, E> {
    if !field.optional {
        return reference(model, field.ty, k);
    }
    let child = model.resolve(field.ty, k)?;
    for id in model.ids() {
        k.unit()?;
        if let Shape::Presence(actual) = model.get(id, k)?.shape {
            if model.resolve(actual, k)? == child {
                return match id {
                    Id::Graph(id) => Ok(TargetTypeRefV1::Graph(id)),
                    Id::Library(i) => k.copy(&model.support[i].reference),
                };
            }
        }
    }
    Err(E::MissingReference)
}
fn owned(
    model: &Model<'_>,
    value: Reference<'_>,
    optional: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if optional {
        return Ok(true);
    }
    Ok(match model.get(model.resolve(value, k)?, k)?.shape {
        Shape::Scalar(
            ScalarKind::String
            | ScalarKind::Bytes
            | ScalarKind::BigInt
            | ScalarKind::Decimal
            | ScalarKind::Json
            | ScalarKind::Regex,
        ) => true,
        Shape::Scalar(_) | Shape::Range(_) => false,
        Shape::Tuple(v) if v.len() == 0 => false,
        _ => true,
    })
}
fn node_fields<'a>(
    node: Node<'a>,
    mut f: impl FnMut(Option<usize>, usize, Field<'a>, Option<(&'a str, &'a str)>) -> Result<(), E>,
) -> Result<(), E> {
    match node.shape {
        Shape::Record { fields, .. } => {
            for (i, field) in fields.iter().enumerate() {
                f(None, i, field, None)?;
            }
        }
        Shape::Union { cases, .. } => {
            for (ci, case) in cases.iter().enumerate() {
                for (i, field) in case.fields.iter().enumerate() {
                    f(Some(ci), i, field, Some((case.name, field.name)))?;
                }
            }
        }
        Shape::Newtype { underlying, .. } => f(
            None,
            0,
            Field {
                name: "value",
                wire_name: "value",
                ty: underlying,
                optional: false,
                visibility: Visibility::Private,
                origin: node.origin,
            },
            None,
        )?,
        _ => {}
    }
    Ok(())
}
fn node_cases(node: Node<'_>, mut f: impl FnMut(usize, &str) -> Result<(), E>) -> Result<(), E> {
    match node.shape {
        Shape::Enum { cases, .. } => {
            for (i, case) in cases.iter().enumerate() {
                f(i, &case.name)?;
            }
        }
        Shape::Union { cases, .. } => {
            for (i, case) in cases.iter().enumerate() {
                f(i, case.name)?;
            }
        }
        _ => {}
    }
    Ok(())
}
