//! Original Codec representation positions select native owners rather than Store wrappers.
use super::super::super::native_members::rejected;
use super::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::*, target_types::TargetTypeRefV1,
};
pub(in crate::semantic::render::typescript) fn apply<'a>(
    abi: &CodecRuntimeAbiV1,
    images: &mut [SupportImage<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    for selected in &abi.representations {
        owner.unit()?;
        let source = match &selected.position {
            CodecRepresentationPositionV1::Argument { source, .. }
            | CodecRepresentationPositionV1::Return { source, .. }
            | CodecRepresentationPositionV1::ResultArm { source, .. } => source,
        };
        if !matches!(source, TargetTypeRefV1::Library { .. }) {
            continue;
        }
        use CodecRepresentationOwnerV1 as O;
        if !matches!(
            selected.owner,
            O::EncodeLimits
                | O::DecodeLimits
                | O::EncodeError
                | O::DecodeError
                | O::Schema
                | O::Identity
                | O::HostResult
        ) {
            continue;
        }
        let mut found = false;
        for image in images.iter_mut() {
            owner.unit()?;
            if !owner.with_wire(
                request,
                |k| k.equal(source, &image.definition.reference),
                rejected,
            )? {
                continue;
            }
            if found {
                return owner.reject(rejected(TargetResourceReadErrorV1::DuplicateKey));
            }
            found = true;
            let kind = if selected.owner == O::HostResult {
                let SupportTypeShapeV1::Result { ok, error } = &image.definition.shape else {
                    return owner.reject(rejected(TargetResourceReadErrorV1::ProjectionMismatch));
                };
                SupportKind::CodecHostResult { value: ok, error }
            } else {
                SupportKind::CodecNative(selected.owner)
            };
            match image.kind {
                SupportKind::Metadata | SupportKind::Stored => image.kind = kind,
                SupportKind::CodecNative(actual) if actual == selected.owner => {}
                SupportKind::CodecHostResult { .. } if selected.owner == O::HostResult => {}
                _ => return owner.reject(rejected(TargetResourceReadErrorV1::ProjectionMismatch)),
            }
        }
        if !found {
            return owner.reject(rejected(TargetResourceReadErrorV1::MissingReference));
        }
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn member(
    owner: CodecRepresentationOwnerV1,
) -> Option<(&'static str, &'static str, bool)> {
    use CodecRepresentationOwnerV1::*;
    Some(match owner {
        EncodeLimits => ("encodeLimits", "EncodeLimits", false),
        DecodeLimits => ("decodeLimits", "DecodeLimits", false),
        EncodeError => ("encodeError", "EncodeError", true),
        DecodeError => ("decodeError", "DecodeError", true),
        Schema => ("schema", "SchemaDescriptor", true),
        Identity => ("identity", "CodecIdentity", true),
        _ => return None,
    })
}
