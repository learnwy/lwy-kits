use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::TargetVisibilityV1,
};
pub(in crate::semantic::render::cpp) enum ExternalSchema {
    Json,
}
pub(in crate::semantic::render::cpp) struct Schema {
    pub(in crate::semantic::render::cpp) graph: Option<TypeId>,
    pub(in crate::semantic::render::cpp) name: String,
    pub(in crate::semantic::render::cpp) kind: &'static str,
    pub(in crate::semantic::render::cpp) children: Vec<Option<usize>>,
    pub(in crate::semantic::render::cpp) length: u64,
    pub(in crate::semantic::render::cpp) leaf: Option<String>,
    pub(in crate::semantic::render::cpp) external: Option<ExternalSchema>,
}
pub(in crate::semantic::render::cpp) fn index(
    rows: &[Schema],
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<usize, E> {
    for (i, row) in rows.iter().enumerate() {
        k.unit()?;
        if row.graph == Some(id) {
            return Ok(i);
        }
    }
    Err(E::MissingReference)
}
fn child(rows: &[Schema], id: TypeId, k: &mut Kernel<'_, '_>) -> Result<Option<usize>, E> {
    Ok(Some(index(rows, id, k)?))
}
pub(in crate::semantic::render::cpp) fn field(
    r: &TypeEmissionRequest,
    f: &RenderedField,
    k: &mut Kernel<'_, '_>,
) -> Result<TypeId, E> {
    if !f.optional {
        return Ok(f.ty);
    }
    for n in &r.graph.nodes {
        k.unit()?;
        if matches!(n.shape,TypeShape::Presence(t) if t==f.ty) {
            return Ok(n.id);
        }
    }
    Err(E::MissingReference)
}
pub(in crate::semantic::render::cpp) fn numeric(s: ScalarKind) -> Option<u32> {
    if let Some((_, _, kind)) = s.fixed_integer() {
        return Some(kind);
    }
    Some(match s {
        ScalarKind::BigInt => 8,
        ScalarKind::Decimal => 9,
        ScalarKind::Float32 => 10,
        ScalarKind::Float64 => 11,
        ScalarKind::Duration => 12,
        _ => return None,
    })
}
pub(in crate::semantic::render::cpp) fn range_kind(
    r: &TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<u32, E> {
    for node in &r.graph.nodes {
        k.unit()?;
        if node.id == id {
            if let TypeShape::Scalar(s) = node.shape {
                return s
                    .fixed_integer()
                    .map(|(_, _, kind)| kind)
                    .ok_or(E::HelperMismatch);
            }
            return Err(E::HelperMismatch);
        }
    }
    Err(E::MissingReference)
}
pub(in crate::semantic::render::cpp) fn schemas(
    r: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Schema>, E> {
    let mut rows = Vec::new();
    k.admit_items(r.graph.nodes.len() as u64)?;
    rows.try_reserve_exact(r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for n in &r.graph.nodes {
        rows.push(Schema {
            graph: Some(n.id),
            name: format!("T{}", n.id.0),
            kind: "",
            children: Vec::new(),
            length: 0,
            leaf: None,
            external: None,
        });
    }
    for (at, n) in r.graph.nodes.iter().enumerate() {
        k.unit()?;
        let capacity = match &n.shape {
            TypeShape::Tuple(v) => v.len(),
            TypeShape::Callable(call) => call.parameters.len().checked_add(1).ok_or(E::Limit)?,
            TypeShape::Record { fields, .. } => fields.len(),
            TypeShape::Enum { cases, .. } => cases.len(),
            TypeShape::Union { cases, .. } => cases.len(),
            _ => 6,
        };
        let mut ids = Vec::new();
        k.admit_items(capacity as u64)?;
        ids.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
        let mut external = None;
        let mut leaf = None;
        let mut length = 0;
        let kind = match &n.shape {
            TypeShape::Scalar(s) => match s {
                ScalarKind::Unit => "LWY_VALUE_UNIT",
                ScalarKind::Bool => "LWY_VALUE_BOOL",
                ScalarKind::Never => "LWY_VALUE_NEVER",
                ScalarKind::Json => {
                    external = Some(ExternalSchema::Json);
                    "LWY_VALUE_VARIANT"
                }
                _ => {
                    leaf = Some(if let Some(kind) = numeric(*s) {
                        format!("lwy_numeric_value_work_port_v1({kind})")
                    } else {
                        match s {
                            ScalarKind::Scalar => "lwy_text_scalar_leaf_work_port_v1()",
                            ScalarKind::String => "lwy_text_string_leaf_work_port_v1()",
                            ScalarKind::Bytes => "lwy_bytes_leaf_work_port_v1()",
                            ScalarKind::Regex => "lwy_regex_leaf_work_port_v1()",
                            _ => return Err(E::HelperMismatch),
                        }
                        .into()
                    });
                    "LWY_VALUE_LEAF"
                }
            },
            TypeShape::Range(element) => {
                let kind = range_kind(r, *element, k)?;
                leaf = Some(format!(
                    "lwy_numeric_range_work_port_v1(static_cast<lwy_num_kind>({kind}))"
                ));
                "LWY_VALUE_LEAF"
            }
            TypeShape::Tuple(items) => {
                for id in items {
                    ids.push(child(&rows, *id, k)?);
                }
                "LWY_VALUE_TUPLE"
            }
            TypeShape::Array { element, length: n } => {
                length = *n;
                ids.push(child(&rows, *element, k)?);
                "LWY_VALUE_ARRAY"
            }
            TypeShape::List(t) => {
                ids.push(child(&rows, *t, k)?);
                "LWY_VALUE_LIST"
            }
            TypeShape::Set(t) => {
                ids.push(child(&rows, *t, k)?);
                "LWY_VALUE_SET"
            }
            TypeShape::Map { key, value } => {
                ids.push(child(&rows, *key, k)?);
                ids.push(child(&rows, *value, k)?);
                "LWY_VALUE_MAP"
            }
            TypeShape::Option(t) | TypeShape::Nullable(t) | TypeShape::Presence(t) => {
                ids.push(None);
                ids.push(child(&rows, *t, k)?);
                "LWY_VALUE_VARIANT"
            }
            TypeShape::Result { ok, error } => {
                ids.push(child(&rows, *ok, k)?);
                ids.push(child(&rows, *error, k)?);
                "LWY_VALUE_VARIANT"
            }
            TypeShape::Outcome { success, error } => {
                ids.push(child(&rows, *success, k)?);
                ids.push(child(&rows, *error, k)?);
                ids.extend([None; 4]);
                "LWY_VALUE_VARIANT"
            }
            TypeShape::Record { fields, .. } => {
                for f in fields {
                    ids.push(child(&rows, field(r, f, k)?, k)?);
                }
                "LWY_VALUE_RECORD"
            }
            TypeShape::Enum { cases, .. } => {
                ids.resize(cases.len(), None);
                "LWY_VALUE_VARIANT"
            }
            TypeShape::Union { cases, .. } => {
                for (case, c) in cases.iter().enumerate() {
                    if c.fields.is_empty() {
                        ids.push(None);
                        continue;
                    }
                    let mut fields = Vec::new();
                    k.admit_items(c.fields.len() as u64)?;
                    fields
                        .try_reserve_exact(c.fields.len())
                        .map_err(|_| E::Limit)?;
                    for f in &c.fields {
                        fields.push(child(&rows, field(r, f, k)?, k)?);
                    }
                    let payload = rows.len();
                    k.admit_items(1)?;
                    rows.try_reserve(1).map_err(|_| E::Limit)?;
                    rows.push(Schema {
                        graph: None,
                        name: format!("T{}Payload{case}", n.id.0),
                        kind: "LWY_VALUE_TUPLE",
                        children: fields,
                        length: 0,
                        leaf: None,
                        external: None,
                    });
                    ids.push(Some(payload));
                }
                "LWY_VALUE_VARIANT"
            }
            TypeShape::Callable(call) => {
                for parameter in &call.parameters {
                    ids.push(child(&rows, parameter.ty, k)?);
                }
                ids.push(child(&rows, call.returns, k)?);
                "LWY_VALUE_FUNCTION"
            }
            TypeShape::Newtype { underlying, .. } => {
                ids.push(child(&rows, *underlying, k)?);
                "LWY_VALUE_RECORD"
            }
            // These require their actual separately selected runtime/representation
            // issuer. Emitting ordinary storage here would erase affine authority.
            _ => return Err(E::HelperMismatch),
        };
        k.admit_items(ids.len() as u64)?;
        rows[at].kind = kind;
        rows[at].children = ids;
        rows[at].length = length;
        rows[at].leaf = leaf;
        rows[at].external = external;
    }
    Ok(rows)
}

#[derive(Clone)]
pub(in crate::semantic::render::cpp) enum OperationBody {
    Clone,
    Equal,
    Compare,
    CodeCall,
    Release,
    Literal(ScalarKind),
    Range { kind: u32 },
    Make { tag: u64, payload: Option<usize> },
    Project { path: Vec<usize>, tag: Option<u64> },
    Match { tag: u64 },
    Update { field: usize },
    Sequence,
    Map,
    Set,
}

pub(in crate::semantic::render::cpp) fn visibility(v: Visibility) -> TargetVisibilityV1 {
    if v == Visibility::Public {
        TargetVisibilityV1::Public
    } else {
        TargetVisibilityV1::OwnerModule
    }
}
