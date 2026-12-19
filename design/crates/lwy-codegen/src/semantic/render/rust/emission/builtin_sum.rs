//! Source case adapters for the exact SDK optional and sum carriers.
use super::emission_ir::{RustContextV1, RustResultV1};
use super::projection;
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::ValueOperationRoleV1 as Role,
};

pub(super) struct Case {
    pub member: &'static str,
    pub tag: u8,
    pub payload: Option<(TypeId, &'static str)>,
    make: &'static str,
    status: Option<&'static str>,
}

pub(super) fn cases(
    shape: &TypeShape,
    mut visit: impl FnMut(Case) -> Result<(), E>,
) -> Result<(), E> {
    let mut case = |member, tag, payload, make, status| {
        visit(Case {
            member,
            tag,
            payload,
            make,
            status,
        })
    };
    match *shape {
        TypeShape::Option(ty) => {
            case("none", 0, None, "none", None)?;
            case("some", 1, Some((ty, "some_value")), "some", None)?;
        }
        TypeShape::Nullable(ty) => {
            case("null", 0, None, "null", None)?;
            case("value", 1, Some((ty, "non_null_value")), "non_null", None)?;
        }
        TypeShape::Presence(ty) => {
            case("absent", 0, None, "absent", None)?;
            case("present", 1, Some((ty, "present_value")), "present", None)?;
        }
        TypeShape::Result { ok, error } => {
            case("ok", 0, Some((ok, "ok_value")), "ok", None)?;
            case("error", 1, Some((error, "error_value")), "err", None)?;
        }
        TypeShape::Outcome { success, error } => {
            case(
                "success",
                0,
                Some((success, "success_value")),
                "success",
                None,
            )?;
            case(
                "failure",
                1,
                Some((error, "failure_value")),
                "failure",
                None,
            )?;
            case("denied", 2, None, "payload_free_outcome", Some("Denied"))?;
            case(
                "cancelled",
                3,
                None,
                "payload_free_outcome",
                Some("Cancelled"),
            )?;
            case(
                "deadline",
                4,
                None,
                "payload_free_outcome",
                Some("Deadline"),
            )?;
            case(
                "unavailable",
                5,
                None,
                "payload_free_outcome",
                Some("Unavailable"),
            )?;
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn stem(role: Role) -> Result<&'static str, E> {
    match role {
        Role::CaseMake => Ok("sum_make"),
        Role::MatchView => Ok("sum_match"),
        Role::Project => Ok("sum_project"),
        _ => Err(E::GraphInvalid),
    }
}

pub(in crate::semantic::render::rust) fn emit(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    cases(&node.shape, |case| {
        let output = names::ty(node.id, k)?;
        let start = function(node, &case, Role::CaseMake, out, k)?;
        out.push(
            "(work:&mut Work,store:&mut Store,entries:&crate::Entries",
            k,
        )?;
        if let Some((ty, _)) = case.payload {
            out.push(",value:", k)?;
            super::construction::input::parameter(r, ty, out, k)?;
        }
        out.push(")->HostCall<", k)?;
        out.push(&output, k)?;
        out.push(">{\n", k)?;
        let temporary = if let Some((ty, _)) = case.payload {
            root(r, ty, out, k)?
        } else {
            false
        };
        out.push("let result=store.", k)?;
        out.push(case.make, k)?;
        out.push("(work,&entries.definitions.s", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        if case.payload.is_some() {
            out.push(if temporary { ",&root" } else { ",root" }, k)?;
        }
        if let Some(status) = case.status {
            out.push(",OutcomeStatus::", k)?;
            out.push(status, k)?;
        }
        out.push(");", k)?;
        if temporary {
            out.push("root.release();", k)?;
        }
        out.push("result}\n", k)?;
        out.declaration(
            node.id,
            Role::CaseMake,
            Some(case.member),
            start,
            RustResultV1::HostCall,
            RustContextV1::WorkStoreEntries,
            k,
        )?;

        let start = function(node, &case, Role::MatchView, out, k)?;
        receiver(&output, out, k)?;
        out.push("HostCall<bool>{if let Err(e)=entries.definitions.s", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push(".validate(work,value){return Call::Completed(Err(e));}work.charge(1).map(|()|Ok(value.case_tag()==", k)?;
        out.unsigned(u64::from(case.tag), k)?;
        out.push("))}\n", k)?;
        out.declaration(
            node.id,
            Role::MatchView,
            Some(case.member),
            start,
            RustResultV1::HostCall,
            RustContextV1::WorkEntries,
            k,
        )?;

        if let Some((ty, method)) = case.payload {
            let start = function(node, &case, Role::Project, out, k)?;
            receiver(&output, out, k)?;
            out.push("HostCall<::std::option::Option<", k)?;
            out.push(&names::ty(ty, k)?, k)?;
            out.push(">>{if let Err(e)=entries.definitions.s", k)?;
            out.unsigned(u64::from(node.id.0), k)?;
            out.push(
                ".validate(work,value){return Call::Completed(Err(e));}value.",
                k,
            )?;
            out.push(method, k)?;
            out.push("(work)", k)?;
            projection::carrier(r, ty, true, out, k)?;
            out.push("}\n", k)?;
            out.declaration(
                node.id,
                Role::Project,
                Some(case.member),
                start,
                RustResultV1::HostCallOptional,
                RustContextV1::WorkEntries,
                k,
            )?;
        }
        Ok(())
    })
}

fn function(
    node: &TypeNode,
    case: &Case,
    role: Role,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<u64, E> {
    let start = out.position();
    out.push("pub(crate) fn ", k)?;
    out.push(
        &names::operation(node.id, stem(role)?, Some(case.tag as usize), k)?,
        k,
    )?;
    Ok(start)
}

fn receiver(owner: &str, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("(work:&mut Work,entries:&crate::Entries,value:&", k)?;
    out.push(owner, k)?;
    out.push(")->", k)
}

fn root(
    r: &TypeEmissionRequest,
    ty: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let node = rep::node(r, ty, k)?;
    if rep::identity(&node.shape).is_some() {
        out.push("let root=value.as_core();", k)?;
        return Ok(false);
    }
    if rep::stored(node) {
        out.push("let root=value;", k)?;
        return Ok(false);
    }
    let method = match node.shape {
        TypeShape::Scalar(ScalarKind::Bool) => "boolean",
        TypeShape::Scalar(ScalarKind::UInt64) => "integer",
        TypeShape::Scalar(ScalarKind::Unit) | TypeShape::Tuple(_) => "unit",
        _ => return Err(E::GraphInvalid),
    };
    out.push("let root=match store.", k)?;
    out.push(method, k)?;
    out.push("(work,&entries.definitions.s", k)?;
    out.unsigned(u64::from(ty.0), k)?;
    if method != "unit" {
        out.push(",value", k)?;
    }
    out.push("){Call::Completed(Ok(v))=>v,Call::Completed(Err(e))=>return Call::Completed(Err(e)),Call::Halted(s)=>return Call::Halted(s)};", k)?;
    Ok(true)
}
