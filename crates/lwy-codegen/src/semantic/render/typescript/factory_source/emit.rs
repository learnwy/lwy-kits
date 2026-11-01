//! Coordinate validation, source emission and actual artifact collection.
use super::{artifacts, model::*, source, validation};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};
pub(in crate::semantic::render::typescript) fn emit<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualFactory<'f>, SourceTypeRenderErrorV1> {
    validation::check(input, owner)?;
    let (roles, text, type_label) = source::emit(input, owner)?;
    artifacts::collect(input, &roles, text, type_label, owner)
}
