use crate::semantic::target_binding_plan::TargetBindingReadErrorV1 as E;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_resource::wire::closed_wire::*;

pub(in crate::semantic::target_binding_plan) fn entry(
    a: GeneratedBodyEntryV1<'_>,
    b: GeneratedBodyEntryV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    k.unit()?;
    Ok(match (a, b) {
        (
            GeneratedBodyEntryV1::Binding {
                leaf: a,
                key: ak,
                role: ar,
            },
            GeneratedBodyEntryV1::Binding {
                leaf: b,
                key: bk,
                role: br,
            },
        ) => {
            ar == br
                && crate::semantic::target_binding_plan::syntax::same(a, b, k)?
                && k.equal(ak, bk)?
        }
        (
            GeneratedBodyEntryV1::TypeOperation {
                type_id: a,
                role: ar,
                member: am,
            },
            GeneratedBodyEntryV1::TypeOperation {
                type_id: b,
                role: br,
                member: bm,
            },
        ) => {
            a == b
                && ar == br
                && match (am, bm) {
                    (Some(a), Some(b)) => {
                        crate::semantic::target_binding_plan::syntax::same(a, b, k)?
                    }
                    (None, None) => true,
                    _ => false,
                }
        }
        (
            GeneratedBodyEntryV1::CodecOperation {
                type_id: a,
                role: ar,
                identity: ai,
            },
            GeneratedBodyEntryV1::CodecOperation {
                type_id: b,
                role: br,
                identity: bi,
            },
        ) => a == b && ar == br && k.equal(ai, bi)?,
        _ => false,
    })
}
pub(in crate::semantic::target_binding_plan) fn signature(
    a: GeneratedBodySignatureV1<'_>,
    b: GeneratedBodySignatureV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(match (a, b) {
        (GeneratedBodySignatureV1::Binding(a), GeneratedBodySignatureV1::Binding(b)) => {
            k.equal(a, b)?
        }
        (
            GeneratedBodySignatureV1::TypeOperation(a),
            GeneratedBodySignatureV1::TypeOperation(b),
        ) => k.equal(a, b)?,
        _ => false,
    })
}
pub(in crate::semantic::target_binding_plan) fn value(
    a: GeneratedBodyValueV1<'_>,
    b: GeneratedBodyValueV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(match (a, b) {
        (GeneratedBodyValueV1::BindingParameter(a), GeneratedBodyValueV1::BindingParameter(b)) => {
            k.equal(a, b)?
        }
        (GeneratedBodyValueV1::BindingReturn(a), GeneratedBodyValueV1::BindingReturn(b)) => {
            k.equal(a, b)?
        }
        (GeneratedBodyValueV1::TypeParameter(a), GeneratedBodyValueV1::TypeParameter(b)) => {
            k.equal(a, b)?
        }
        (
            GeneratedBodyValueV1::TypeReturn {
                r#type: a,
                ownership: ao,
            },
            GeneratedBodyValueV1::TypeReturn {
                r#type: b,
                ownership: bo,
            },
        ) => ao == bo && k.equal(a, b)?,
        _ => false,
    })
}
pub(in crate::semantic::target_binding_plan) fn representation(
    a: GeneratedBodyRepresentationInputV1<'_>,
    b: GeneratedBodyRepresentationInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(value(a.value, b.value, k)?
        && k.equal(a.revision, b.revision)?
        && k.equal(a.binding, b.binding)?)
}
pub(in crate::semantic::target_binding_plan) fn adapter(
    a: GeneratedBodyAdapterInputV1<'_>,
    b: GeneratedBodyAdapterInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(a.binding, b.binding)?
        || !signature(a.signature, b.signature, k)?
        || a.representations.len() != b.representations.len()
    {
        return Ok(false);
    }
    for (a, b) in a.representations.iter().zip(b.representations) {
        k.unit()?;
        if !representation(*a, *b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn adapters(
    a: &[GeneratedBodyAdapterInputV1<'_>],
    b: &[GeneratedBodyAdapterInputV1<'_>],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        k.unit()?;
        if !adapter(*a, *b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn path(
    a: &[String],
    b: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        if !crate::semantic::target_binding_plan::syntax::same(a, b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn declaration(
    a: &GeneratedBodyDeclarationV1,
    b: &GeneratedBodyDeclarationV1,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(a.origin == b.origin
        && a.kind == b.kind
        && a.visibility == b.visibility
        && k.equal(&a.target, &b.target)?
        && k.equal(&a.emitted, &b.emitted)?
        && k.equal(&a.span, &b.span)?)
}
pub(in crate::semantic::target_binding_plan) fn control(
    a: Option<&crate::semantic::target_binding_plan::BindingControlPlanV1>,
    b: Option<&crate::semantic::target_binding_plan::BindingControlPlanV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(match (a, b) {
        (Some(a), Some(b)) => k.equal(a, b)?,
        (None, None) => true,
        _ => false,
    })
}
