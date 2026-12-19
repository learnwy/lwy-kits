//! Stored declarations are forward owners; native views are result-only leaves.
use super::*;
use crate::semantic::target_resource::SupportTypeShapeV1 as S;
pub(in crate::semantic::render::typescript) fn declarations<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if !matches!(image.kind, SupportKind::Stored) {
            continue;
        }
        t.syntax("const ", w)?;
        t.identifier(&image.names.declaration, w)?;
        t.syntax("=binder.declareValue<", w)?;
        t.identifier(&image.names.local, w)?;
        t.syntax(">(", w)?;
        if let S::Scalar(kind) = image.definition.shape {
            super::super::scalar::source_type(
                t,
                &image.names.local,
                &super::super::super::super::representation::scalar_storage(kind),
                w,
            )?;
        } else {
            property_type(t, image, w)?;
        }
        t.syntax(");if(", w)?;
        t.identifier(&image.names.declaration, w)?;
        t.syntax(".kind===\"err\")return ", w)?;
        t.identifier(&image.names.declaration, w)?;
        t.syntax(";\n", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn registrations<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    result_only: bool,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if matches!(image.kind, SupportKind::Metadata | SupportKind::Alias(_))
            || (image.kind.is_result_only() && !matches!(image.kind, SupportKind::CodecNative(_)))
                != result_only
        {
            continue;
        }
        t.syntax("const ", w)?;
        t.identifier(&image.names.binding, w)?;
        t.syntax("=", w)?;
        super::selection::select(t, image, input, w)?;
        t.syntax(";if(", w)?;
        t.identifier(&image.names.binding, w)?;
        t.syntax(".kind===\"err\")return ", w)?;
        t.identifier(&image.names.binding, w)?;
        t.syntax(";\n", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn define<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if !matches!(image.kind, SupportKind::Stored) {
            continue;
        }
        t.syntax("{const defined=", w)?;
        t.identifier(&image.names.declaration, w)?;
        t.syntax(".value.define(", w)?;
        representation(
            t,
            R::Supplied(&image.definition.reference),
            input,
            RepresentationUse::SelectedValue,
            w,
        )?;
        t.syntax(");if(defined.kind===\"err\")return defined;}\n", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn selected_representations<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let mut first = input.types.is_empty();
    for image in input.support {
        w.unit()?;
        if matches!(image.kind, SupportKind::Metadata) {
            continue;
        }
        if !first {
            t.syntax(",", w)?;
        }
        first = false;
        t.string(&image.names.local, w)?;
        t.syntax(":", w)?;
        representation(
            t,
            R::Supplied(&image.definition.reference),
            input,
            RepresentationUse::SelectedResult,
            w,
        )?;
    }
    Ok(())
}
