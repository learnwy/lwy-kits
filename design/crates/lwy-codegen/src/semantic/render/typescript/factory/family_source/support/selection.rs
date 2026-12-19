//! Library declarations call real public binders without synthetic graph IDs.
use super::*;
use crate::semantic::target_resource::SupportTypeShapeV1 as S;
pub(in crate::semantic::render::typescript) fn select<'a>(
    t: &mut Tokens<'a>,
    image: &'a SupportImage<'a>,
    input: &FamilyInput<'a>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if let SupportKind::CodecNative(kind) = image.kind {
        let Some((member, _, _)) = super::super::super::super::support_images::codec_member(kind)
        else {
            return w.reject(mismatch());
        };
        qualified(t, input.namespaces.values, "ok", w)?;
        t.syntax("(lwyCodecSupport.value.", w)?;
        t.identifier(member, w)?;
        return t.syntax(")", w);
    }
    if let SupportKind::CodecHostResult { value, error } = image.kind {
        t.push(
            crate::semantic::render::typescript::text::TypeScriptTokenV1::CodecCall {
                namespace: input.namespaces.runtime,
                entry: None,
                export: crate::semantic::target_resource::CodecRuntimeSignatureV1::HostResult,
            },
            w,
        )?;
        t.syntax("binder,", w)?;
        representation(
            t,
            R::Supplied(value),
            input,
            RepresentationUse::SelectedResult,
            w,
        )?;
        t.syntax(",", w)?;
        representation(
            t,
            R::Supplied(error),
            input,
            RepresentationUse::SelectedResult,
            w,
        )?;
        return t.syntax(")", w);
    }
    match image.kind {
        SupportKind::OptionalResult { child, issuer } => {
            t.syntax("binder.", w)?;
            t.identifier(&issuer.target.name, w)?;
            t.syntax("(", w)?;
            representation(
                t,
                R::Supplied(child),
                input,
                RepresentationUse::SelectedResult,
                w,
            )?;
            return t.syntax(")", w);
        }
        SupportKind::HostResult {
            value,
            error,
            issuer,
        } => {
            t.syntax("binder.", w)?;
            t.identifier(&issuer.target.name, w)?;
            t.syntax("(", w)?;
            representation(
                t,
                R::Supplied(value),
                input,
                RepresentationUse::SelectedResult,
                w,
            )?;
            t.syntax(",", w)?;
            representation(
                t,
                R::Supplied(error),
                input,
                RepresentationUse::SelectedResult,
                w,
            )?;
            return t.syntax(")", w);
        }
        SupportKind::Stored => {}
        SupportKind::CodecNative(_) | SupportKind::CodecHostResult { .. } => {
            return w.reject(mismatch());
        }
        _ => return w.reject(mismatch()),
    }
    match &image.definition.shape {
        S::Scalar(kind) => super::super::scalar::select(
            t,
            &image.names.local,
            &super::super::super::super::representation::scalar_storage(*kind),
            &input.namespaces,
            w,
        ),
        S::Record { fields, .. } => {
            t.syntax("(()=>{", w)?;
            for (i, f) in fields.iter().enumerate() {
                w.unit()?;
                if !f.optional {
                    continue;
                }
                t.syntax("const ", w)?;
                temporary(t, i, w)?;
                t.syntax("=binder.absence({type:profile.optionalFields[", w)?;
                t.string(&image.names.local, w)?;
                t.syntax("][", w)?;
                t.string(&f.name, w)?;
                t.syntax("],kind:\"presence\",element:", w)?;
                representation(
                    t,
                    R::Supplied(&f.ty),
                    input,
                    RepresentationUse::DeclaredValue,
                    w,
                )?;
                t.syntax("});if(", w)?;
                temporary(t, i, w)?;
                t.syntax(".kind===\"err\")return ", w)?;
                temporary(t, i, w)?;
                t.syntax(";", w)?;
            }
            t.syntax("return binder.record<", w)?;
            t.identifier(&image.names.local, w)?;
            t.syntax(",", w)?;
            super::binding_type::field_types(t, fields, input, w)?;
            t.syntax(">({type:", w)?;
            property_type(t, image, w)?;
            t.syntax(",wrapper:", w)?;
            t.identifier(&image.names.wrapper, w)?;
            t.syntax(",names:[", w)?;
            for (i, f) in fields.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax(",", w)?;
                }
                t.string(&f.name, w)?;
            }
            t.syntax("],fields:[", w)?;
            for (i, f) in fields.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax(",", w)?;
                }
                if f.optional {
                    temporary(t, i, w)?;
                    t.syntax(".value.representation", w)?;
                } else {
                    representation(
                        t,
                        R::Supplied(&f.ty),
                        input,
                        RepresentationUse::DeclaredValue,
                        w,
                    )?;
                }
            }
            t.syntax("]});})()", w)
        }
        S::Enum { cases, .. } => {
            t.syntax("binder.nominalSum<", w)?;
            t.identifier(&image.names.local, w)?;
            t.syntax(",readonly [", w)?;
            for (i, _) in cases.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax(",", w)?;
                }
                t.syntax("readonly []", w)?;
            }
            t.syntax("]>({type:", w)?;
            property_type(t, image, w)?;
            t.syntax(",wrapper:", w)?;
            t.identifier(&image.names.wrapper, w)?;
            t.syntax(",cases:[", w)?;
            for (i, c) in cases.iter().enumerate() {
                w.unit()?;
                if i != 0 {
                    t.syntax(",", w)?;
                }
                t.syntax("{name:", w)?;
                t.string(&c.name, w)?;
                t.syntax(",fields:[]}", w)?;
            }
            t.syntax("]})", w)
        }
        S::Result { ok, error } => {
            t.syntax("binder.result({type:", w)?;
            property_type(t, image, w)?;
            t.syntax(",success:", w)?;
            representation(
                t,
                R::Supplied(ok),
                input,
                RepresentationUse::DeclaredValue,
                w,
            )?;
            t.syntax(",failure:", w)?;
            representation(
                t,
                R::Supplied(error),
                input,
                RepresentationUse::DeclaredValue,
                w,
            )?;
            t.syntax("})", w)
        }
        S::Tuple(children) if children.is_empty() => {
            t.syntax("binder.unit(", w)?;
            property_type(t, image, w)?;
            t.syntax(")", w)
        }
        _ => w.reject(mismatch()),
    }
}
