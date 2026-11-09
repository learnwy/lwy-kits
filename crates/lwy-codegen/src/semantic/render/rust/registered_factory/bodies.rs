use super::plan;
use crate::semantic::render::rust::emission_ir::ordinary_registration::Implementation;
use crate::semantic::render::rust::registered_factory::{Constructor, Form};
use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::request::ByteRange;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, closed_wire::Kernel},
};

pub(in crate::semantic::render::rust) fn source(
    r: &TypeEmissionRequest,
    plan: &[Constructor<'_>],
    implementations: &mut Vec<Implementation>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("use std::rc::Rc;\nuse lwy_app_core::{binding::*, execution::{Call, Work, MemoryLease}, value::{*, nominal::*}};\nuse crate::{values::*, definitions::*};\n", k)?;
    for c in plan {
        k.unit()?;
        let name = names::ty(c.node.id, k)?;
        o.push("pub(crate) type H_", k)?;
        o.push(&c.name, k)?;
        o.push(" = for<'a> fn(&mut CallContext<'a>, &D_", k)?;
        o.push(&c.name, k)?;
        plan::parameters(r, c, o, k)?;
        o.push(") -> BindingCall<", k)?;
        o.push(&name, k)?;
        o.push(">;\n", k)?;
        o.push("pub(crate) struct D_", k)?;
        o.push(&c.name, k)?;
        o.push(" { pub _memory: MemoryLease, pub definitions: Rc<Definitions>, pub helper: RegisteredHelper<H_", k)?;
        o.push(&c.name, k)?;
        o.push(">, pub port: ", k)?;
        match c.form {
            Form::Empty => {
                o.push("BoundCase0<", k)?;
                o.push(&name, k)?;
                o.push("Marker>", k)?;
            }
            Form::UInt64 => {
                o.push("BoundCase1<", k)?;
                o.push(&name, k)?;
                o.push("Marker, Integer<UInt64>>", k)?;
            }
            Form::List(id) => {
                o.push("BoundCase1<", k)?;
                o.push(&name, k)?;
                o.push("Marker, ", k)?;
                rep::kind(r, id, o, k)?;
                o.push(">", k)?;
            }
            Form::Patch | Form::Fields => {
                o.push("BoundCase0<", k)?;
                o.push(&name, k)?;
                o.push("Marker>", k)?;
            }
        }
        if matches!(c.form, Form::UInt64) {
            o.push(", pub scalar: BoundInteger<UInt64>", k)?;
        }
        o.push(" }\n", k)?;
        let helper = o.position();
        o.push("pub(crate) fn helper_", k)?;
        o.push(&c.name, k)?;
        o.push("(c: &mut CallContext<'_>, d: &D_", k)?;
        o.push(&c.name, k)?;
        plan::parameters(r, c, o, k)?;
        o.push(") -> BindingCall<", k)?;
        o.push(&name, k)?;
        o.push("> {\n", k)?;
        if matches!(c.form, Form::UInt64) {
            o.push("let temporary = match d.scalar.value(c, a0)? { Call::Completed(v) => v, Call::Halted(s) => return Ok(Call::Halted(s)) };\n", k)?;
        }
        if matches!(c.form, Form::Patch | Form::Fields) {
            super::product::construct(r, c, o, k)?;
        } else {
            o.push("d.port.make(c", k)?;
            o.push(
                match c.form {
                    Form::Empty => "",
                    Form::UInt64 => ", &temporary",
                    Form::List(_) => ", a0",
                    Form::Patch | Form::Fields => return Err(E::GraphInvalid),
                },
                k,
            )?;
            o.push(").map(|call| call.map(|inner| ", k)?;
            o.push(&name, k)?;
            o.push(" { inner }))\n", k)?;
        }
        o.push("}\n", k)?;
        let helper = ByteRange {
            start: helper,
            end: o.position(),
        };
        o.push("pub(crate) fn call_", k)?;
        o.push(&c.name, k)?;
        o.push("(c: &mut CallContext<'_>, d: &D_", k)?;
        o.push(&c.name, k)?;
        plan::parameters(r, c, o, k)?;
        o.push(") -> BindingCall<", k)?;
        o.push(&name, k)?;
        o.push("> { c.with_helper(&d.helper, |c, h| h(c, d", k)?;
        plan::flat_arguments(c, o, k)?;
        o.push("))? }\n", k)?;
        let dispatch = o.position();
        o.push("pub(crate) fn dispatch_", k)?;
        o.push(&c.name, k)?;
        o.push("(c: &mut CallContext<'_>, d: &Rc<D_", k)?;
        o.push(&c.name, k)?;
        o.push(">, args: &", k)?;
        plan::arguments(r, c, o, k)?;
        o.push(") -> BindingCall<", k)?;
        o.push(&name, k)?;
        o.push("> { call_", k)?;
        o.push(&c.name, k)?;
        o.push("(c, d", k)?;
        plan::unpack(c, o, k)?;
        o.push(") }\n", k)?;
        if o.is_writing() {
            k.admit_items(1)?;
            implementations.try_reserve(1).map_err(|_| E::Limit)?;
            implementations.push(Implementation {
                ty: c.node.id,
                entry: k.copy(&c.name)?,
                helper,
                dispatch: ByteRange {
                    start: dispatch,
                    end: o.position(),
                },
            });
        }
    }
    Ok(())
}
