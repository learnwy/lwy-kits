use crate::semantic::render::cpp::{
    graph::graph_model::{OperationBody as Body, Schema, visibility as public},
    pipeline::emission_ir::CppArgumentsV1,
};
use crate::semantic::{graph::*, target_resource::TargetResourceReadErrorV1 as E, target_types::*};
pub(in crate::semantic::render::cpp) fn operations(
    n: &TypeNode,
    owner: usize,
    row: &Schema,
    rows: &[Schema],
    boolean: Option<usize>,
    add: &mut impl FnMut(
        ValueOperationRoleV1,
        Option<String>,
        Vec<usize>,
        usize,
        TargetVisibilityV1,
        Body,
        CppArgumentsV1,
    ) -> Result<(), E>,
) -> Result<(), E> {
    for (tag, payload) in row.children.iter().enumerate() {
        let (member, visibility, fields) = match &n.shape {
            TypeShape::Enum { cases, .. } => (
                cases[tag].name.clone(),
                public(cases[tag].constructor_visibility),
                vec![],
            ),
            TypeShape::Union { cases, .. } => (
                cases[tag].name.clone(),
                public(cases[tag].constructor_visibility),
                payload.map_or_else(Vec::new, |i| {
                    rows[i].children.iter().flatten().copied().collect()
                }),
            ),
            TypeShape::Option(_) => (
                ["none", "some"][tag].into(),
                TargetVisibilityV1::Public,
                payload.iter().copied().collect(),
            ),
            TypeShape::Nullable(_) => (
                ["null", "value"][tag].into(),
                TargetVisibilityV1::Public,
                payload.iter().copied().collect(),
            ),
            TypeShape::Presence(_) => (
                ["absent", "present"][tag].into(),
                TargetVisibilityV1::Public,
                payload.iter().copied().collect(),
            ),
            TypeShape::Result { .. } => (
                ["ok", "error"][tag].into(),
                TargetVisibilityV1::Public,
                payload.iter().copied().collect(),
            ),
            TypeShape::Outcome { .. } => (
                [
                    "success",
                    "failure",
                    "cancelled",
                    "denied",
                    "deadline",
                    "unavailable",
                ][tag]
                    .into(),
                TargetVisibilityV1::Public,
                payload.iter().copied().collect(),
            ),
            _ => return Err(E::HelperMismatch),
        };
        let tuple = matches!(n.shape, TypeShape::Union { .. })
            .then_some(*payload)
            .flatten();
        add(
            ValueOperationRoleV1::CaseMake,
            Some(member.clone()),
            fields.clone(),
            owner,
            visibility,
            Body::Make {
                tag: tag as u64,
                payload: tuple,
            },
            CppArgumentsV1::Values,
        )?;
        if let Some(boolean) = boolean {
            add(
                ValueOperationRoleV1::MatchView,
                Some(member.clone()),
                vec![owner],
                boolean,
                TargetVisibilityV1::Public,
                Body::Match { tag: tag as u64 },
                CppArgumentsV1::Values,
            )?;
        }
        for (i, f) in fields.iter().enumerate() {
            let name = if let TypeShape::Union { cases, .. } = &n.shape {
                format!("{}.{}", member, cases[tag].fields[i].name)
            } else {
                member.clone()
            };
            add(
                ValueOperationRoleV1::Project,
                Some(name),
                vec![owner],
                *f,
                if let TypeShape::Union { cases, .. } = &n.shape {
                    public(cases[tag].fields[i].visibility)
                } else {
                    TargetVisibilityV1::Public
                },
                Body::Project {
                    path: if tuple.is_some() { vec![0, i] } else { vec![0] },
                    tag: Some(tag as u64),
                },
                CppArgumentsV1::Values,
            )?;
        }
    }

    Ok(())
}
