//! Library nominal declarations use the same class recipe as graph declarations.
use super::super::super::{
    native_types::*,
    nominal_image,
    role_text::{self, TypeName},
    tokens::Tokens,
};
use crate::semantic::render::typescript::package::core::model::rejected;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        SourceTargetWorkV1, SupportTypeDefinitionV1, SupportTypeShapeV1 as S,
        TargetResourceReadErrorV1 as E,
    },
};
pub(in crate::semantic::render::typescript::package) fn ambient<'a>(
    t: &mut Tokens<'a>,
    definition: &'a SupportTypeDefinitionV1,
    names: &'a [TypeName<'a>],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    if !matches!(definition.shape, S::Record { .. } | S::Enum { .. }) {
        return Ok(false);
    }
    nominal_image::ambient_header(t, role_text::name(&definition.reference, names, w)?, w)?;
    match &definition.shape {
        S::Record { fields, .. } => {
            t.syntax("readonly [", w)?;
            for (i, f) in fields.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax(",", w)?;
                }
                t.identifier(role_text::name(&f.ty, names, w)?, w)?;
            }
            t.syntax("]", w)?;
        }
        S::Enum { cases, .. } => {
            for (i, c) in cases.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax("|", w)?;
                }
                t.string(&c.name, w)?;
            }
            if cases.is_empty() {
                t.syntax("never", w)?;
            }
        }
        _ => return w.reject(rejected(E::ProjectionMismatch)),
    }
    nominal_image::ambient_end(t, w)?;
    Ok(true)
}
pub(in crate::semantic::render::typescript::package) fn runtime<'a>(
    t: &mut Tokens<'a>,
    image: &'a super::super::super::support_images::SupportImage<'a>,
    input: &super::super::super::family_source::FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    use super::super::super::{
        family_source, signature_plan::ReferencePlan as R, support_images::SupportKind as K,
    };
    if let K::Alias(id) = image.kind {
        t.syntax("export type ", w)?;
        t.identifier(&image.names.local, w)?;
        t.syntax("=", w)?;
        family_source::image_type_name(t, R::Graph(id), input, w)?;
        t.syntax(";\n", w)?;
        return Ok(true);
    }
    if matches!(image.kind, K::Stored)
        && matches!(image.definition.shape, S::Record { .. } | S::Enum { .. })
    {
        nominal_image::runtime(
            t,
            &image.names.local,
            &image.names.wrapper,
            input.namespaces.runtime,
            input.namespaces.values,
            w,
        )?;
        return Ok(true);
    }
    match image.kind {
        K::OptionalResult { child, .. } => {
            t.syntax("export type ", w)?;
            t.identifier(&image.names.local, w)?;
            t.syntax("=", w)?;
            qualified(t, input.namespaces.runtime, "NativeOptionalV1", w)?;
            t.syntax("<", w)?;
            family_source::image_type_name(t, R::Supplied(child), input, w)?;
            t.syntax(">;\n", w)?;
            Ok(true)
        }
        K::HostResult { value, error, .. } => {
            t.syntax("export type ", w)?;
            t.identifier(&image.names.local, w)?;
            t.syntax("=", w)?;
            qualified(t, input.namespaces.values, "Result", w)?;
            t.syntax("<", w)?;
            family_source::image_type_name(t, R::Supplied(value), input, w)?;
            t.syntax(",", w)?;
            family_source::image_type_name(t, R::Supplied(error), input, w)?;
            t.syntax(">;\n", w)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}
