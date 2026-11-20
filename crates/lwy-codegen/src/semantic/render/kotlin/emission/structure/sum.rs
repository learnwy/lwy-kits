//! Actual case observations and typed payload acquisitions; observation never borrows a payload.
use crate::semantic::render::kotlin::{shape, text::Text};

use crate::semantic::{
    graph::*,
    request::ByteRange,
    symbol::EmittedSymbol,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

use crate::semantic::render::kotlin::emission_ir::{
    DeclarationDraft as Operation, KotlinContextV1, KotlinResultV1,
};

pub(in crate::semantic::render::kotlin::emission) struct Case {
    pub(in crate::semantic::render::kotlin::emission) member: &'static str,
    pub(in crate::semantic::render::kotlin::emission) method: &'static str,
    pub(in crate::semantic::render::kotlin::emission) payload: Option<TypeId>,
}
pub(in crate::semantic::render::kotlin::emission) fn cases(shape: &TypeShape) -> [Option<Case>; 6] {
    let mut result = std::array::from_fn(|_| None);
    let mut set = |index: usize, member, method, payload| {
        result[index] = Some(Case {
            member,
            method,
            payload,
        });
    };
    match shape {
        TypeShape::Option(t) => {
            set(0, "none", "None", None);
            set(1, "some", "Some", Some(*t));
        }
        TypeShape::Presence(t) => {
            set(0, "absent", "Absent", None);
            set(1, "present", "Present", Some(*t));
        }
        TypeShape::Nullable(t) => {
            set(0, "null", "Null", None);
            set(1, "value", "Value", Some(*t));
        }
        TypeShape::Result { ok, error } => {
            set(0, "ok", "Ok", Some(*ok));
            set(1, "error", "Error", Some(*error));
        }
        TypeShape::Outcome { success, error } => {
            set(0, "success", "Success", Some(*success));
            set(1, "failure", "Failure", Some(*error));
            set(2, "denied", "Denied", None);
            set(3, "cancelled", "Cancelled", None);
            set(4, "deadline", "Deadline", None);
            set(5, "unavailable", "Unavailable", None);
        }
        _ => {}
    }
    result
}

pub(in crate::semantic::render::kotlin::emission) fn source(
    out: &mut Text,
    node: &TypeNode,
    nodes: &[TypeNode],
    path: &str,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Operation>, E> {
    let mut result = Vec::new();
    let mut boolean = None;
    for candidate in nodes {
        k.unit()?;
        if matches!(candidate.shape, TypeShape::Scalar(ScalarKind::Bool)) {
            boolean = Some(candidate.id);
            break;
        }
    }
    for case in cases(&node.shape).into_iter().flatten() {
        k.unit()?;
        for (prefix, role, returned) in [
            ("matches", ValueOperationRoleV1::MatchView, boolean),
            ("project", ValueOperationRoleV1::Project, case.payload),
        ] {
            let Some(returned) = returned else { continue };
            let suffix = crate::semantic::render::kotlin::text::string(k, |out, k| {
                out.push("_", k)?;
                out.push(prefix, k)?;
                out.push(case.method, k)
            })?;
            let target = crate::semantic::render::kotlin::emission::ranges::index::target(
                node.id, &suffix, path, None, plan, k,
            )?;
            let start = out.position();
            declaration(out, node.id, returned, &target, prefix, case.method, k)?;
            let returned_node = shape::find(nodes, returned, k)?;
            let ownership = if shape::owned(&returned_node.shape) {
                ReturnOwnership::Owned
            } else {
                ReturnOwnership::Value
            };
            k.admit_items(4)?;
            let mut parameters = Vec::new();
            parameters.try_reserve_exact(1).map_err(|_| E::Limit)?;
            parameters.push(TargetParameterV1 {
                r#type: TargetTypeRefV1::Graph(node.id),
                ownership: Ownership::Borrow,
            });
            let mut arguments = Vec::new();
            arguments.try_reserve_exact(1).map_err(|_| E::Limit)?;
            arguments.push(Ownership::Borrow);
            result.try_reserve(1).map_err(|_| E::Limit)?;
            result.push(Operation {
                operation: TypeOperationV1 {
                    type_id: node.id,
                    role,
                    member: Some(crate::semantic::render::kotlin::text::string(
                        k,
                        |out, k| out.push(case.member, k),
                    )?),
                    target,
                    signature: ConcreteTargetSignatureV1 {
                        context: TargetContextV1::None,
                        parameters,
                        returns: TargetTypeRefV1::Graph(returned),
                        return_ownership: ownership,
                        convention: TargetConventionV1::Leaf,
                    },
                    visibility: TargetVisibilityV1::Public,
                    ownership: arguments,
                    return_ownership: ownership,
                },
                witnesses: Vec::new(),
                construction: None,
                context: KotlinContextV1::None,
                result: KotlinResultV1::Call,
                span: ByteRange {
                    start,
                    end: out.position(),
                },
            });
        }
    }
    super::sum_construct::source(out, node, nodes, path, plan, &mut result, k)?;
    Ok(result)
}
fn declaration(
    out: &mut Text,
    id: TypeId,
    returned: TypeId,
    target: &EmittedSymbol,
    prefix: &str,
    case: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("public fun ", k)?;
    out.push(&target.name, k)?;
    out.push("(value: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): Call<", k)?;
    shape::ty(out, returned, k)?;
    out.push("> = value.", k)?;
    out.push(prefix, k)?;
    out.push(case, k)?;
    out.push("()\n", k)
}
