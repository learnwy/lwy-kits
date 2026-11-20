pub(in crate::semantic::render::cpp) use crate::semantic::render::cpp::graph::graph_model::OperationBody as Body;
use crate::semantic::render::cpp::graph::graph_model::visibility as public;
use crate::semantic::render::cpp::{
    graph::graph_model::{self, Schema},
    pipeline::emission_ir::*,
};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};
pub(in crate::semantic::render::cpp) struct Op {
    pub(in crate::semantic::render::cpp) api: TypeOperationV1,
    pub(in crate::semantic::render::cpp) owner: usize,
    pub(in crate::semantic::render::cpp) parameters: Vec<usize>,
    pub(in crate::semantic::render::cpp) result: usize,
    pub(in crate::semantic::render::cpp) body: Body,
    pub(in crate::semantic::render::cpp) physical: CppArgumentsV1,
}
fn scalar(r: &TypeEmissionRequest, s: ScalarKind) -> Option<TypeId> {
    r.graph
        .nodes
        .iter()
        .find_map(|n| matches!(n.shape,TypeShape::Scalar(t) if t==s).then_some(n.id))
}
pub(in crate::semantic::render::cpp) fn operations(
    r: &TypeEmissionRequest,
    rows: &[Schema],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Op>, E> {
    let mut out = Vec::new();
    for (owner, n) in r.graph.nodes.iter().enumerate() {
        k.unit()?;
        let row = &rows[owner];
        k.admit_items(
            (r.graph.nodes.len() as u64)
                .checked_mul(2)
                .ok_or(E::Limit)?,
        )?;
        let unit = scalar(r, ScalarKind::Unit)
            .map(|id| graph_model::index(rows, id, k))
            .transpose()?;
        let boolean = scalar(r, ScalarKind::Bool)
            .map(|id| graph_model::index(rows, id, k))
            .transpose()?;
        let ordered = scalar(r, ScalarKind::Int32)
            .map(|id| graph_model::index(rows, id, k))
            .transpose()?;
        let equality = super::graph_protocols::available(
            r,
            rows,
            owner,
            super::graph_protocols::Law::Equality,
            k,
        )?;
        let ordering = super::graph_protocols::available(
            r,
            rows,
            owner,
            super::graph_protocols::Law::Order,
            k,
        )?;
        let range_kind = if let TypeShape::Range(element) = n.shape {
            Some(graph_model::range_kind(r, element, k)?)
        } else {
            None
        };
        let mut add = |role,
                       member: Option<String>,
                       parameters: Vec<usize>,
                       result: usize,
                       visibility,
                       body,
                       physical|
         -> Result<(), E> {
            k.admit_items((1 + parameters.len()) as u64)?;
            out.try_reserve(1).map_err(|_| E::Limit)?;
            let returns = rows[result].graph.ok_or(E::MissingReference)?;
            let mut ps = Vec::new();
            ps.try_reserve_exact(parameters.len())
                .map_err(|_| E::Limit)?;
            for i in &parameters {
                ps.push(TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(rows[*i].graph.ok_or(E::MissingReference)?),
                    ownership: Ownership::Borrow,
                });
            }
            let name = format!("T{}_op{}", n.id.0, out.len());
            k.ident(&name)?;
            let ownership = vec![Ownership::Borrow; parameters.len()];
            let api = TypeOperationV1 {
                type_id: n.id,
                role,
                member,
                target: EmittedSymbol {
                    module: vec!["lwy_generated".into(), "Types".into()],
                    name,
                    artifact: "include/lwy-generated/types.hpp".into(),
                },
                signature: ConcreteTargetSignatureV1 {
                    context: TargetContextV1::Call,
                    parameters: ps,
                    returns: TargetTypeRefV1::Graph(returns),
                    return_ownership: ReturnOwnership::Value,
                    convention: TargetConventionV1::Leaf,
                },
                visibility,
                ownership,
                return_ownership: ReturnOwnership::Value,
            };
            let mut api = api;
            if role == ValueOperationRoleV1::Clone {
                api.signature.return_ownership = ReturnOwnership::Owned;
                api.return_ownership = ReturnOwnership::Owned;
            }
            if role == ValueOperationRoleV1::Release {
                api.signature.parameters[0].ownership = Ownership::Own;
                api.ownership[0] = Ownership::Own;
            }
            out.push(Op {
                api,
                owner,
                parameters,
                result,
                body,
                physical,
            });
            Ok(())
        };
        if matches!(n.shape, TypeShape::Scalar(ScalarKind::Never)) {
            continue;
        }
        add(
            ValueOperationRoleV1::Clone,
            None,
            vec![owner],
            owner,
            TargetVisibilityV1::Public,
            Body::Clone,
            CppArgumentsV1::Values,
        )?;
        if let Some(unit) = unit {
            add(
                ValueOperationRoleV1::Release,
                None,
                vec![owner],
                unit,
                TargetVisibilityV1::Public,
                Body::Release,
                CppArgumentsV1::Values,
            )?;
        }
        if equality {
            if let Some(boolean) = boolean {
                add(
                    ValueOperationRoleV1::Equal,
                    None,
                    vec![owner, owner],
                    boolean,
                    TargetVisibilityV1::Public,
                    Body::Equal,
                    CppArgumentsV1::Values,
                )?;
            }
        }
        if ordering {
            if let Some(ordered) = ordered {
                add(
                    ValueOperationRoleV1::Compare,
                    None,
                    vec![owner, owner],
                    ordered,
                    TargetVisibilityV1::Public,
                    Body::Compare,
                    CppArgumentsV1::Order,
                )?;
            }
        }
        match &n.shape {
            TypeShape::Range(_) => add(
                ValueOperationRoleV1::Make,
                None,
                vec![],
                owner,
                TargetVisibilityV1::Public,
                Body::Range {
                    kind: range_kind.ok_or(E::MissingReference)?,
                },
                CppArgumentsV1::Range,
            )?,
            TypeShape::Scalar(ScalarKind::Json) => {}
            TypeShape::Scalar(s) => add(
                ValueOperationRoleV1::Make,
                None,
                vec![],
                owner,
                TargetVisibilityV1::Public,
                Body::Literal(*s),
                CppArgumentsV1::Literal(*s),
            )?,
            TypeShape::Tuple(_) | TypeShape::Record { .. } | TypeShape::Newtype { .. } => {
                let visibility = match &n.shape {
                    TypeShape::Newtype { .. } => TargetVisibilityV1::OwnerModule,
                    TypeShape::Record { fields, .. }
                        if fields.iter().any(|f| f.visibility == Visibility::Private) =>
                    {
                        TargetVisibilityV1::OwnerModule
                    }
                    _ => TargetVisibilityV1::Public,
                };
                let fields: Vec<_> = row
                    .children
                    .iter()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .ok_or(E::MissingReference)?;
                add(
                    ValueOperationRoleV1::Make,
                    None,
                    fields.clone(),
                    owner,
                    visibility,
                    Body::Make {
                        tag: 0,
                        payload: None,
                    },
                    CppArgumentsV1::Values,
                )?;
                for (i, field) in fields.iter().enumerate() {
                    let (member, visibility) = match &n.shape {
                        TypeShape::Record { fields, .. } => {
                            (Some(fields[i].name.clone()), public(fields[i].visibility))
                        }
                        TypeShape::Newtype { .. } => (None, TargetVisibilityV1::OwnerModule),
                        _ => (Some(i.to_string()), TargetVisibilityV1::Public),
                    };
                    add(
                        ValueOperationRoleV1::Project,
                        member.clone(),
                        vec![owner],
                        *field,
                        visibility,
                        Body::Project {
                            path: vec![i],
                            tag: None,
                        },
                        CppArgumentsV1::Values,
                    )?;
                    if matches!(n.shape, TypeShape::Record { .. }) {
                        add(
                            ValueOperationRoleV1::Update,
                            member,
                            vec![owner, *field],
                            owner,
                            visibility,
                            Body::Update { field: i },
                            CppArgumentsV1::Values,
                        )?;
                    }
                }
            }
            TypeShape::Callable(call) => {
                let mut parameters = vec![owner];
                parameters
                    .try_reserve_exact(row.children.len().saturating_sub(1))
                    .map_err(|_| E::Limit)?;
                parameters.extend(
                    row.children
                        .iter()
                        .take(row.children.len() - 1)
                        .flatten()
                        .copied(),
                );
                let result = row
                    .children
                    .last()
                    .copied()
                    .flatten()
                    .ok_or(E::MissingReference)?;
                add(
                    ValueOperationRoleV1::CallableEntry,
                    None,
                    parameters,
                    result,
                    TargetVisibilityV1::CompilerPrivate,
                    Body::CodeCall,
                    CppArgumentsV1::Code,
                )?;
                let emitted = out.last_mut().ok_or(E::MissingReference)?;
                // Direct compiled Source entry, distinct from a native helper
                // that requests a callback through Begin/Resume/Cancel channels.
                emitted.api.signature.convention = TargetConventionV1::Leaf;
                for (actual, expected) in emitted
                    .api
                    .signature
                    .parameters
                    .iter_mut()
                    .skip(1)
                    .zip(&call.parameters)
                {
                    actual.ownership = expected.ownership;
                }
                emitted.api.ownership.clear();
                emitted.api.ownership.push(Ownership::Borrow);
                emitted
                    .api
                    .ownership
                    .extend(call.parameters.iter().map(|p| p.ownership));
                emitted.api.signature.return_ownership = call.return_ownership;
                emitted.api.return_ownership = call.return_ownership;
            }
            TypeShape::List(_) | TypeShape::Array { .. } => add(
                ValueOperationRoleV1::Make,
                None,
                vec![row.children[0].ok_or(E::MissingReference)?],
                owner,
                TargetVisibilityV1::Public,
                Body::Sequence,
                CppArgumentsV1::Sequence,
            )?,
            TypeShape::Map { .. } => add(
                ValueOperationRoleV1::Make,
                None,
                row.children
                    .iter()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .ok_or(E::MissingReference)?,
                owner,
                TargetVisibilityV1::Public,
                Body::Map,
                CppArgumentsV1::Map,
            )?,
            TypeShape::Set(_) => add(
                ValueOperationRoleV1::Make,
                None,
                vec![row.children[0].ok_or(E::MissingReference)?],
                owner,
                TargetVisibilityV1::Public,
                Body::Set,
                CppArgumentsV1::Set,
            )?,
            _ => super::graph_sums::operations(n, owner, row, rows, boolean, &mut add)?,
        }
    }
    Ok(out)
}
