//! Real owners for admitted library images, including result-only native views.
mod declaration;
mod binding_type;
mod selection;
mod registration;
use super::super::super::{
    native_types::{self, *},
    signature_plan::ReferencePlan as R,
    support_images::*,
    tokens::Tokens,
};
use super::{model::*, syntax::*};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
    target_types::TargetTypeRefV1,
};
pub(in crate::semantic::render::typescript) use binding_type::binding_type;
pub(in crate::semantic::render::typescript) use declaration::{
    optional_fields, profile, representations, tuple_names,
};
pub(in crate::semantic::render::typescript) use registration::{
    declarations, define, registrations, selected_representations,
};

pub(in crate::semantic::render::typescript) enum Image<'a> {
    Graph(&'a NativeType<'a>),
    Support(&'a SupportImage<'a>),
}
pub(in crate::semantic::render::typescript) enum RepresentationUse {
    DeclaredValue,
    SelectedValue,
    SelectedResult,
}

pub(in crate::semantic::render::typescript) fn resolve<'a>(
    reference: R<'_>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Image<'a>, SourceTypeRenderErrorV1> {
    let graph = match reference {
        R::Graph(id) => Some(id),
        R::Supplied(TargetTypeRefV1::Graph(id)) => Some(*id),
        _ => None,
    };
    if let Some(id) = graph {
        return Ok(Image::Graph(native_types::find(id, input.types, owner)?));
    }
    let R::Supplied(reference) = reference else {
        unreachable!("graph returned");
    };
    for image in input.support {
        if owner.with_wire(
            owner.request(),
            |k| k.equal(reference, &image.definition.reference),
            |_| mismatch(),
        )? {
            return match image.kind {
                SupportKind::Alias(id) => {
                    Ok(Image::Graph(native_types::find(id, input.types, owner)?))
                }
                SupportKind::Metadata => owner.reject(mismatch()),
                _ => Ok(Image::Support(image)),
            };
        }
    }
    owner.reject(mismatch())
}
pub(in crate::semantic::render::typescript) fn type_name<'a>(
    tokens: &mut Tokens<'a>,
    reference: R<'_>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match resolve(reference, input, owner)? {
        Image::Graph(ty) => tokens.identifier(ty.name, owner),
        Image::Support(image) => tokens.identifier(&image.names.local, owner),
    }
}
pub(in crate::semantic::render::typescript) fn binding<'a>(
    tokens: &mut Tokens<'a>,
    reference: R<'_>,
    input: &FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match resolve(reference, input, owner)? {
        Image::Graph(ty) => tokens.identifier(ty.binding, owner)?,
        Image::Support(image) => tokens.identifier(&image.names.binding, owner)?,
    }
    tokens.syntax(".value", owner)
}
pub(in crate::semantic::render::typescript) fn representation<'a>(
    tokens: &mut Tokens<'a>,
    reference: R<'_>,
    input: &FamilyInput<'a>,
    usage: RepresentationUse,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    match resolve(reference, input, owner)? {
        Image::Graph(ty) => {
            if matches!(usage, RepresentationUse::DeclaredValue) {
                return super::syntax::representation(tokens, ty.source.id, input.types, owner);
            }
            selected_representation(tokens, ty, owner)
        }
        Image::Support(image) => {
            if image.kind.is_result_only() {
                if !matches!(usage, RepresentationUse::SelectedResult) {
                    return owner.reject(mismatch());
                }
                return binding(tokens, reference, input, owner);
            }
            if matches!(image.kind, SupportKind::CodecNative(_)) {
                return binding(tokens, reference, input, owner);
            }
            if matches!(usage, RepresentationUse::DeclaredValue) {
                tokens.identifier(&image.names.declaration, owner)?;
                return tokens.syntax(".value.representation", owner);
            }
            binding(tokens, reference, input, owner)?;
            match &image.definition.shape {
                crate::semantic::target_resource::SupportTypeShapeV1::Scalar(kind) => {
                    let storage = super::super::super::representation::scalar_storage(*kind);
                    if matches!(
                        storage,
                        super::super::super::representation::ScalarStorage::RegexRoot
                    ) {
                        tokens.syntax(".storedRepresentation", owner)?;
                    } else if !direct_representation(
                        &super::super::super::representation::StorageIr::Scalar(storage),
                    ) {
                        tokens.syntax(".representation", owner)?;
                    }
                }
                _ => tokens.syntax(".representation", owner)?,
            }
            Ok(())
        }
    }
}
pub(in crate::semantic::render::typescript) fn property_type<'a>(
    tokens: &mut Tokens<'a>,
    image: &'a SupportImage<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    super::scalar::profile_name(tokens, &image.names.local, owner)
}
