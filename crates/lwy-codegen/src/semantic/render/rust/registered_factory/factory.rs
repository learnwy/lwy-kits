use super::plan;
use crate::semantic::render::rust::emission_ir::ordinary_registration::Registration;
use crate::semantic::render::rust::registered_factory::{Constructor, Form};
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::request::ByteRange;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, closed_wire::Kernel},
};

fn actual(c: &Constructor<'_>, leaf: bool, o: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    o.push(
        if leaf {
            "EntryExpectation { entry: "
        } else {
            "HelperExpectation { helper: "
        },
        k,
    )?;
    if leaf {
        o.literal(&c.name, k)?;
        o.push(", helper: ", k)?;
    }
    let helper = crate::semantic::render::rust::text::string(k, |o, k| {
        o.push("h_", k)?;
        o.push(&c.name, k)
    })?;
    let body = crate::semantic::render::rust::text::string(k, |o, k| {
        o.push("b_", k)?;
        o.push(&c.name, k)
    })?;
    o.literal(&helper, k)?;
    o.push(", body: ", k)?;
    o.literal(&body, k)?;
    if leaf {
        o.push(", role: EntryRole::", k)?;
        o.push(
            if c.member.is_some() {
                "CaseConstructor"
            } else {
                "Constructor"
            },
            k,
        )?;
    }
    o.push(", arguments: ", k)?;
    plan::descriptor(c, o, k)?;
    o.push(", result: I", k)?;
    o.unsigned(u64::from(c.node.id.0), k)?;
    o.push(" }", k)
}
pub(in crate::semantic::render::rust) fn source(
    r: &TypeEmissionRequest,
    constructors: &[Constructor<'_>],
    module: &str,
    factory: &mut ByteRange,
    registrations: &mut Vec<Registration>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("use std::rc::Rc;\nuse lwy_app_core::{binding::*, execution::{Call, Work}, value::{*, nominal::*}};\nuse lwy_app_core::std::numbers::NumberLimits;\nuse crate::{values::*, definitions::*};\nuse super::{Entries, bodies::*};\nmacro_rules! bound { ($e:expr) => { match $e? { Call::Completed(v) => v, Call::Halted(s) => return Ok(Call::Halted(s)) } }; }\n", k)?;
    o.push("pub(crate) fn bind(work:&mut Work,store:&mut Store,limits:BindingLimits,independently_expected:&ModuleExpectation)->BindingCall<HostModule<Entries>>{bind_with_inputs(work,store,limits,independently_expected,None,None)}\n", k)?;
    let start = o.position();
    o.push("pub(crate) fn bind_with_inputs(work: &mut Work, store: &mut Store, limits: BindingLimits, independently_expected: &ModuleExpectation, key_seed: Option<u64>, number_limits: Option<NumberLimits>) -> BindingCall<HostModule<Entries>> {\n if independently_expected.module != ", k)?;
    o.literal(module, k)?;
    o.push(" { return Err(BindingMisuse::Association); }\n let definitions = match Definitions::new(work, store, key_seed) { Call::Completed(Ok(d)) => Rc::new(d), Call::Completed(Err(e)) => return Err(e.into()), Call::Halted(s) => return Ok(Call::Halted(s)) };\n HostModule::bind(work, store, limits, independently_expected, |b, work| {\n", k)?;
    for c in constructors {
        k.unit()?;
        let helper = o.position();
        o.push("let h_", k)?;
        o.push(&c.name, k)?;
        o.push(" = bound!(b.helper(work, ", k)?;
        actual(c, false, o, k)?;
        o.push(", helper_", k)?;
        o.push(&c.name, k)?;
        o.push(" as H_", k)?;
        o.push(&c.name, k)?;
        o.push("));\n", k)?;
        let helper = ByteRange {
            start: helper,
            end: o.position(),
        };
        o.push("let a_", k)?;
        o.push(&c.name, k)?;
        o.push(" = b.", k)?;
        match c.form {
            Form::Fields => super::product::bind_arguments(r, c, o, k)?,
            Form::Empty => o.push("empty_args()", k)?,
            Form::UInt64 => o.push("uint64_args()", k)?,
            Form::List(id) => {
                o.push("nominal_list_args(&definitions.d", k)?;
                o.unsigned(u64::from(c.node.id.0), k)?;
                o.push(", &definitions.s", k)?;
                o.unsigned(u64::from(id.0), k)?;
                o.push(")?", k)?;
            }
            Form::Patch => {
                let TypeShape::Record { fields, .. } = &c.node.shape else {
                    return Err(E::GraphInvalid);
                };
                o.push("patch_args(&definitions.s", k)?;
                o.unsigned(u64::from(rep::field_reference(r, &fields[1], k)?.0), k)?;
                o.push(", &definitions.s", k)?;
                o.unsigned(u64::from(rep::field_reference(r, &fields[2], k)?.0), k)?;
                o.push(")?", k)?;
            }
        }
        o.push(";\nlet r_", k)?;
        o.push(&c.name, k)?;
        o.push(" = b.nominal_result(work, &definitions.d", k)?;
        o.unsigned(u64::from(c.node.id.0), k)?;
        o.push(", |v: &", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push("| &v.inner, |inner| ", k)?;
        o.push(&names::ty(c.node.id, k)?, k)?;
        o.push(" { inner })?;\n", k)?;
        o.push("let port = b.", k)?;
        o.push(
            match c.form {
                Form::Empty => "case0",
                Form::Patch | Form::Fields => "case0",
                _ => "case1",
            },
            k,
        )?;
        o.push("(&h_", k)?;
        o.push(&c.name, k)?;
        o.push(", definitions.p", k)?;
        o.unsigned(u64::from(c.node.id.0), k)?;
        o.push("_", k)?;
        o.unsigned(c.case as u64, k)?;
        o.push(".clone())?;\n", k)?;
        if matches!(c.form, Form::UInt64) {
            o.push("let scalar = b.integer(&h_", k)?;
            o.push(&c.name, k)?;
            o.push(", &definitions.s", k)?;
            o.unsigned(u64::from(rep::scalar(r, ScalarKind::UInt64, k)?.0), k)?;
            o.push(")?;\n", k)?;
        }
        o.push("let memory = match work.reserve((std::mem::size_of::<D_", k)?;
        o.push(&c.name, k)?;
        o.push(">() + 2 * std::mem::size_of::<usize>()) as u64, 1) { Call::Completed(m) => m, Call::Halted(s) => return Ok(Call::Halted(s)) };\n", k)?;
        o.push("let d_", k)?;
        o.push(&c.name, k)?;
        o.push(" = Rc::new(D_", k)?;
        o.push(&c.name, k)?;
        o.push(
            " { _memory: memory, definitions: Rc::clone(&definitions), helper: h_",
            k,
        )?;
        o.push(&c.name, k)?;
        o.push(", port", k)?;
        if matches!(c.form, Form::UInt64) {
            o.push(", scalar", k)?;
        }
        o.push(" });\n", k)?;
        let leaf = o.position();
        o.push("let e_", k)?;
        o.push(&c.name, k)?;
        o.push(" = bound!(b.leaf(work, ", k)?;
        actual(c, true, o, k)?;
        o.push(", &d_", k)?;
        o.push(&c.name, k)?;
        o.push(".helper, a_", k)?;
        o.push(&c.name, k)?;
        o.push(", r_", k)?;
        o.push(&c.name, k)?;
        o.push(", Rc::clone(&d_", k)?;
        o.push(&c.name, k)?;
        o.push("), dispatch_", k)?;
        o.push(&c.name, k)?;
        o.push("));\n", k)?;
        if o.is_writing() {
            k.admit_items(1)?;
            registrations.try_reserve(1).map_err(|_| E::Limit)?;
            let member = crate::semantic::render::rust::text::string(k, |o, k| {
                o.push("e_", k)?;
                o.push(&c.name, k)
            })?;
            registrations.push(Registration {
                ty: c.node.id,
                entry: k.copy(&c.name)?,
                member,
                helper,
                leaf: ByteRange {
                    start: leaf,
                    end: o.position(),
                },
                returned: ByteRange { start: 0, end: 0 },
            });
        }
    }
    o.push(
        "Ok(Call::Completed(Entries { definitions,number_limits,\n",
        k,
    )?;
    for (index, c) in constructors.iter().enumerate() {
        let returned = o.position();
        o.push("e_", k)?;
        o.push(&c.name, k)?;
        o.push(",\n", k)?;
        if o.is_writing() {
            registrations[index].returned = ByteRange {
                start: returned,
                end: o.position(),
            };
        }
    }
    o.push("}))\n })\n}\n", k)?;
    if o.is_writing() {
        *factory = ByteRange {
            start,
            end: o.position(),
        };
    }
    Ok(())
}
