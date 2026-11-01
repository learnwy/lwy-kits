//! Concrete family types use the same admitted references as selection.
use super::*;
use crate::semantic::target_resource::{ProjectedFieldV1, SupportTypeShapeV1 as S};
pub(in crate::semantic::render::typescript) fn field_types<'a>(
    t: &mut Tokens<'a>,
    fields: &'a [ProjectedFieldV1<TargetTypeRefV1>],
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    t.syntax("readonly [", w)?;
    for (i, f) in fields.iter().enumerate() {
        w.unit()?;
        if i != 0 {
            t.syntax(",", w)?;
        }
        if f.optional {
            qualified(t, input.namespaces.standard, "AbsenceValue", w)?;
            t.syntax("<", w)?;
        }
        type_name(t, R::Supplied(&f.ty), input, w)?;
        if f.optional {
            t.syntax(",\"presence\">", w)?;
        }
    }
    t.syntax("]", w)
}
pub(in crate::semantic::render::typescript) fn binding_type<'a>(
    t: &mut Tokens<'a>,
    image: &'a SupportImage<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if let SupportKind::Alias(id) = image.kind {
        return super::super::binding_type::binding_type(
            t,
            native_types::find(id, input.types, w)?,
            input,
            w,
        );
    }
    t.syntax("Extract<ReturnType<typeof binder.", w)?;
    match image.kind {
        SupportKind::OptionalResult { child, issuer } => {
            t.identifier(&issuer.target.name, w)?;
            t.syntax("<", w)?;
            type_name(t, R::Supplied(child), input, w)?;
            t.syntax(">", w)?;
        }
        SupportKind::HostResult {
            value,
            error,
            issuer,
        } => {
            t.identifier(&issuer.target.name, w)?;
            t.syntax("<", w)?;
            type_name(t, R::Supplied(value), input, w)?;
            t.syntax(",", w)?;
            type_name(t, R::Supplied(error), input, w)?;
            t.syntax(">", w)?;
        }
        SupportKind::Stored => match &image.definition.shape {
            S::Scalar(kind) => super::super::scalar::method_type(
                t,
                &super::super::super::representation::scalar_storage(*kind),
                w,
            )?,
            S::Record { fields, .. } => {
                t.syntax("record<", w)?;
                t.identifier(&image.names.local, w)?;
                t.syntax(",", w)?;
                field_types(t, fields, input, w)?;
                t.syntax(">", w)?;
            }
            S::Enum { cases, .. } => {
                t.syntax("nominalSum<", w)?;
                t.identifier(&image.names.local, w)?;
                t.syntax(",readonly [", w)?;
                for (i, _) in cases.iter().enumerate() {
                    w.unit()?;
                    if i != 0 {
                        t.syntax(",", w)?;
                    }
                    t.syntax("readonly []", w)?;
                }
                t.syntax("]>", w)?;
            }
            S::Result { ok, error } => {
                t.syntax("result<", w)?;
                type_name(t, R::Supplied(ok), input, w)?;
                t.syntax(",", w)?;
                type_name(t, R::Supplied(error), input, w)?;
                t.syntax(">", w)?;
            }
            S::Tuple(children) if children.is_empty() => t.syntax("unit", w)?,
            _ => return w.reject(mismatch()),
        },
        _ => return w.reject(mismatch()),
    }
    t.syntax(">,{kind:\"ok\"}>[\"value\"]", w)
}
