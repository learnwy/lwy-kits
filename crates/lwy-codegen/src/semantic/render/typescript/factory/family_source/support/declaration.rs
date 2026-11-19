//! Profile fields belong to the actual admitted support representation owner.
use super::*;
use crate::semantic::target_resource::SupportTypeShapeV1 as S;
pub(in crate::semantic::render::typescript) fn profile<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if !matches!(image.kind, SupportKind::Stored) {
            continue;
        }
        property(t, &image.names.local, w)?;
        if let S::Scalar(kind) = image.definition.shape {
            super::super::scalar::profile(
                t,
                &super::super::super::super::representation::scalar_storage(kind),
                &input.namespaces,
                w,
            )?;
        } else {
            type_ref(t, &input.namespaces, w)?;
        }
        t.syntax(";", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn representations<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if matches!(image.kind, SupportKind::Metadata) {
            continue;
        }
        property(t, &image.names.local, w)?;
        qualified(
            t,
            input.namespaces.runtime,
            if image.kind.is_result_only() {
                "ResultRepresentationV1"
            } else if matches!(image.kind, SupportKind::CodecNative(_)) {
                "OwnedRepresentationV1"
            } else {
                "ValueRepresentationV1"
            },
            w,
        )?;
        t.syntax("<", w)?;
        t.identifier(&image.names.local, w)?;
        t.syntax(">;", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn optional_fields<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if !matches!(image.kind, SupportKind::Stored) {
            continue;
        }
        let S::Record { fields, .. } = &image.definition.shape else {
            continue;
        };
        property(t, &image.names.local, w)?;
        t.syntax("{", w)?;
        for field in fields {
            w.unit()?;
            if field.optional {
                property(t, &field.name, w)?;
                type_ref(t, &input.namespaces, w)?;
                t.syntax(";", w)?;
            }
        }
        t.syntax("};", w)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn tuple_names<'a>(
    t: &mut Tokens<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for image in input.support {
        w.unit()?;
        if !matches!(image.kind, SupportKind::Stored) {
            continue;
        }
        let S::Tuple(children) = &image.definition.shape else {
            continue;
        };
        property(t, &image.names.local, w)?;
        t.syntax("readonly [", w)?;
        for (i, _) in children.iter().enumerate() {
            w.unit()?;
            if i != 0 {
                t.syntax(",", w)?;
            }
            t.syntax("string", w)?;
        }
        t.syntax("];", w)?;
    }
    Ok(())
}
