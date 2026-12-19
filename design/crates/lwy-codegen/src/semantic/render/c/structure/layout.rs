//! Ordinary schema layout, including synthetic field presence and case products.
use crate::semantic::render::c::{context::*, output::Ledger};
use crate::semantic::{graph::*, validate::*};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
pub(in crate::semantic::render::c) struct Layout {
    pub kind: &'static str,
    pub members: Vec<usize>,
    pub length: u64,
    pub port: &'static str,
}
pub(in crate::semantic::render::c) struct Layouts {
    pub types: BTreeMap<TypeId, usize>,
    pub definitions: Vec<Layout>,
    pub optional: BTreeMap<(TypeId, usize, usize), usize>,
    pub payload: BTreeMap<(TypeId, usize), usize>,
    pub affine: BTreeSet<TypeId>,
    pub json: BTreeSet<usize>,
}
impl Layouts {
    pub fn new(
        valid: &ValidatedRequest<'_>,
        ledger: &mut Ledger<'_>,
    ) -> Result<Self, RenderRejected> {
        let r = valid.request();
        let mut result = Self {
            types: BTreeMap::new(),
            definitions: vec![],
            optional: BTreeMap::new(),
            payload: BTreeMap::new(),
            affine: BTreeSet::new(),
            json: BTreeSet::new(),
        };
        for n in &r.graph.nodes {
            ledger.charge(1)?;
            if matches!(
                n.shape,
                TypeShape::Task { .. }
                    | TypeShape::Resource(_)
                    | TypeShape::Stream { .. }
                    | TypeShape::RuntimeToken { .. }
            ) {
                result.affine.insert(n.id);
            }
        }
        loop {
            let mut changed = false;
            for n in &r.graph.nodes {
                ledger.charge(1)?;
                if matches!(
                    n.shape,
                    TypeShape::Option(_) | TypeShape::Result { .. } | TypeShape::Outcome { .. }
                ) && n
                    .shape
                    .payload_references()
                    .iter()
                    .any(|t| result.affine.contains(t))
                {
                    changed |= result.affine.insert(n.id);
                }
            }
            if !changed {
                break;
            }
        }
        for n in &r.graph.nodes {
            ledger.charge(1)?;
            if result.affine.contains(&n.id) {
                continue;
            }
            if matches!(n.shape, TypeShape::LibraryOpaque { .. }) {
                return Err(missing());
            }
            ledger.charge(n.shape.payload_references().len())?;
            if n.shape
                .payload_references()
                .iter()
                .any(|t| result.affine.contains(t))
            {
                return Err(missing());
            }
            let i = result.add("LWY_VALUE_UNIT", vec![], 0, "", ledger)?;
            result.types.insert(n.id, i);
        }
        for n in &r.graph.nodes {
            let Some(&index) = result.types.get(&n.id) else {
                continue;
            };
            let refs = |ts: &[TypeId]| ts.iter().map(|id| result.types[id]).collect::<Vec<_>>();
            let mut layout = Layout {
                kind: "LWY_VALUE_VARIANT",
                members: vec![],
                length: 0,
                port: "",
            };
            match &n.shape {
                TypeShape::Scalar(k) => match k {
                    ScalarKind::Bool => layout.kind = "LWY_VALUE_BOOL",
                    ScalarKind::Unit => layout.kind = "LWY_VALUE_UNIT",
                    ScalarKind::Never => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "never";
                    }
                    ScalarKind::String => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "lwy_text_string_leaf_port";
                    }
                    ScalarKind::Bytes => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "lwy_bytes_leaf_port";
                    }
                    ScalarKind::Json => {
                        result.json.insert(index);
                    }
                    ScalarKind::Regex => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "lwy_regex_leaf_port";
                    }
                    ScalarKind::Scalar => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "scalar";
                    }
                    kind => {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port =
                            crate::semantic::render::c::emission::scalar::numeric_kind(*kind)
                                .ok_or_else(missing)?;
                    }
                },
                TypeShape::Range(element) => {
                    let TypeShape::Scalar(kind) = valid.node(*element).ok_or_else(missing)?.shape
                    else {
                        return Err(missing());
                    };
                    layout.kind = "LWY_VALUE_LEAF";
                    layout.port = super::range::range_marker(kind).ok_or_else(missing)?;
                }
                TypeShape::Tuple(ts) => {
                    layout.kind = "LWY_VALUE_TUPLE";
                    layout.members = refs(ts);
                }
                TypeShape::Array { element, length } => {
                    layout.kind = "LWY_VALUE_ARRAY";
                    layout.members = refs(&[*element]);
                    layout.length = *length;
                }
                TypeShape::List(t) => {
                    layout.kind = "LWY_VALUE_LIST";
                    layout.members = refs(&[*t]);
                }
                TypeShape::Map { key, value } => {
                    layout.kind = "LWY_VALUE_MAP";
                    layout.members = refs(&[*key, *value]);
                }
                TypeShape::Set(t) => {
                    layout.kind = "LWY_VALUE_SET";
                    layout.members = refs(&[*t]);
                }
                TypeShape::Option(t) | TypeShape::Nullable(t) | TypeShape::Presence(t) => {
                    layout.members = vec![usize::MAX, result.types[t]];
                }
                TypeShape::Result { ok, error } => layout.members = refs(&[*ok, *error]),
                TypeShape::Outcome { success, error } => {
                    layout.members = refs(&[*success, *error]);
                    layout.members.extend([usize::MAX; 4]);
                }
                TypeShape::Record { fields, .. } => {
                    layout.kind = "LWY_VALUE_RECORD";
                    layout.members = result.fields(n.id, 0, fields, ledger)?;
                }
                TypeShape::Enum { cases, .. } => layout.members = vec![usize::MAX; cases.len()],
                TypeShape::Union { cases, .. } => {
                    for (ci, c) in cases.iter().enumerate() {
                        ledger.charge(1)?;
                        let payload = if c.fields.is_empty() {
                            usize::MAX
                        } else {
                            let members = result.fields(n.id, ci, &c.fields, ledger)?;
                            result.add("LWY_VALUE_RECORD", members, 0, "", ledger)?
                        };
                        result.payload.insert((n.id, ci), payload);
                        layout.members.push(payload);
                    }
                }
                TypeShape::Newtype { underlying, .. } => {
                    layout.kind = "LWY_VALUE_RECORD";
                    layout.members = refs(&[*underlying]);
                }
                TypeShape::Codec { value, profile } => {
                    let count = valid
                        .codec_plans()
                        .iter()
                        .filter(|p| p.root == *value && p.identity.profile == *profile)
                        .count();
                    if count == 0 {
                        layout.kind = "LWY_VALUE_LEAF";
                        layout.port = "never";
                    } else {
                        layout.members = vec![usize::MAX; count];
                    }
                }
                TypeShape::Callable(c) => {
                    if c.mode != CallMode::Sync || !c.effects.is_empty() {
                        return Err(missing());
                    }
                    layout.kind = "LWY_VALUE_FUNCTION";
                    layout.members = refs(
                        &c.parameters
                            .iter()
                            .map(|p| p.ty)
                            .chain([c.returns])
                            .collect::<Vec<_>>(),
                    );
                }
                _ => return Err(missing()),
            }
            result.definitions[index] = layout;
        }
        Ok(result)
    }
    fn add(
        &mut self,
        kind: &'static str,
        members: Vec<usize>,
        length: u64,
        port: &'static str,
        ledger: &mut Ledger<'_>,
    ) -> Result<usize, RenderRejected> {
        ledger.charge(1 + members.len())?;
        let index = self.definitions.len();
        self.definitions.push(Layout {
            kind,
            members,
            length,
            port,
        });
        Ok(index)
    }
    fn fields(
        &mut self,
        ty: TypeId,
        case: usize,
        fields: &[RenderedField],
        ledger: &mut Ledger<'_>,
    ) -> Result<Vec<usize>, RenderRejected> {
        let mut members = Vec::new();
        ledger.charge(fields.len())?;
        for (fi, f) in fields.iter().enumerate() {
            let mut i = self.types[&f.ty];
            if f.optional {
                i = self.add("LWY_VALUE_VARIANT", vec![usize::MAX, i], 0, "", ledger)?;
                self.optional.insert((ty, case, fi), i);
            }
            members.push(i);
        }
        Ok(members)
    }
}
