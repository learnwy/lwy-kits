use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::rust) enum Form {
    Empty,
    UInt64,
    List(TypeId),
    Patch,
    Fields,
}
pub(in crate::semantic::render::rust) struct Constructor<'a> {
    pub node: &'a TypeNode,
    pub case: usize,
    pub name: String,
    pub member: Option<&'a str>,
    pub form: Form,
}
pub(in crate::semantic::render::rust) fn plan<'a>(
    r: &'a TypeEmissionRequest,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<Constructor<'a>>, E> {
    let mut output = Vec::new();
    for n in &r.graph.nodes {
        k.unit()?;
        let count = match &n.shape {
            TypeShape::Record { .. } => 1,
            TypeShape::Enum { cases, .. } => cases.len(),
            TypeShape::Union { cases, .. } => cases.len(),
            _ => 0,
        };
        for case in 0..count {
            k.unit()?;
            let (member, public, form) = match &n.shape {
                TypeShape::Record { fields, .. } => (
                    None,
                    fields.iter().all(|f| f.visibility == Visibility::Public),
                    if super::product::legacy_patch(r, fields, k)? {
                        Form::Patch
                    } else {
                        Form::Fields
                    },
                ),
                TypeShape::Enum { cases, .. } => (
                    Some(cases[case].name.as_str()),
                    cases[case].constructor_visibility == Visibility::Public,
                    Form::Empty,
                ),
                TypeShape::Union { cases, .. } => {
                    let fields = &cases[case].fields;
                    let form =
                        if crate::semantic::render::rust::nominal::union::general(r, n, case, k)? {
                            Form::Fields
                        } else {
                            match fields.first() {
                                None => Form::Empty,
                                Some(f) => match rep::node(r, f.ty, k)?.shape {
                                    TypeShape::Scalar(ScalarKind::UInt64) => Form::UInt64,
                                    TypeShape::List(_) => Form::List(f.ty),
                                    _ => return Err(E::GraphInvalid),
                                },
                            }
                        };
                    (
                        Some(cases[case].name.as_str()),
                        cases[case].constructor_visibility == Visibility::Public,
                        form,
                    )
                }
                _ => return Err(E::GraphInvalid),
            };
            if !public {
                continue;
            }
            let name = names::operation(
                n.id,
                if member.is_some() { "case" } else { "make" },
                member.map(|_| case),
                k,
            )?;
            names::checked(&name, limit, k)?;
            let companion = crate::semantic::render::rust::text::string(k, |o, k| {
                o.push("registered_", k)?;
                o.push(&name, k)
            })?;
            names::checked(&companion, limit, k)?;
            k.admit_items(1)?;
            output.try_reserve(1).map_err(|_| E::Limit)?;
            output.push(Constructor {
                node: n,
                case,
                name,
                member,
                form,
            });
        }
    }
    Ok(output)
}
pub(super) fn arguments(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if matches!(c.form, Form::Fields) {
        return super::product::arguments(r, c, o, k);
    }
    o.push(
        match c.form {
            Form::Fields => return Err(E::GraphInvalid),
            Form::Empty => "EmptyArgs",
            Form::UInt64 => "Integer<UInt64>",
            Form::Patch => "PatchArgs",
            Form::List(_) => "Value<",
        },
        k,
    )?;
    if let Form::List(id) = c.form {
        rep::kind(r, id, o, k)?;
        o.push(">", k)?;
    }
    Ok(())
}
pub(super) fn descriptor(
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if matches!(c.form, Form::Fields) {
        return super::product::descriptor(c, o, k);
    }
    o.push("ArgumentDescriptor::", k)?;
    o.push(
        match c.form {
            Form::Fields => return Err(E::GraphInvalid),
            Form::Empty => "Empty",
            Form::UInt64 => "UInt64",
            Form::Patch => "Patch",
            Form::List(_) => "NominalList(",
        },
        k,
    )?;
    if matches!(c.form, Form::List(_)) {
        o.push("I", k)?;
        o.unsigned(u64::from(c.node.id.0), k)?;
        o.push(")", k)?;
    }
    Ok(())
}
pub(super) fn parameters(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match c.form {
        Form::Fields => super::product::parameters(r, c, o, k),
        Form::Empty => Ok(()), Form::UInt64 => o.push(", a0: Integer<UInt64>", k),
        Form::List(id) => { o.push(", a0: &Value<", k)?; rep::kind(r, id, o, k)?; o.push(">", k) },
        Form::Patch => {
            o.push(", a0: Integer<UInt64>, a1: &Value<Presence<Nullable<Text>>>, a2: &Value<Presence<Json>>", k)
        }
    }
}
pub(super) fn flat_arguments(
    c: &Constructor<'_>,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if matches!(c.form, Form::Fields) {
        return super::product::flat_arguments(c, o, k);
    }
    o.push(
        match c.form {
            Form::Fields => return Err(E::GraphInvalid),
            Form::Empty => "",
            Form::UInt64 | Form::List(_) => ", a0",
            Form::Patch => ", a0, a1, a2",
        },
        k,
    )
}
pub(super) fn unpack(c: &Constructor<'_>, o: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if matches!(c.form, Form::Fields) {
        return super::product::unpack(c, o, k);
    }
    o.push(
        match c.form {
            Form::Fields => return Err(E::GraphInvalid),
            Form::Empty => "",
            Form::UInt64 => ", *args",
            Form::List(_) => ", args",
            Form::Patch => ", args.count, &args.name, &args.payload",
        },
        k,
    )
}
