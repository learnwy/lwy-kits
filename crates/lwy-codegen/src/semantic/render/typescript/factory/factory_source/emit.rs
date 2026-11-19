//! Coordinate validation, source emission and actual artifact collection.
pub(in crate::semantic::render::typescript) mod artifacts;
pub(in crate::semantic::render::typescript) mod native_helper;
pub(in crate::semantic::render::typescript) mod private_hash;
pub(in crate::semantic::render::typescript) mod source;

use crate::semantic::render::typescript::factory::factory_source::{checks::validation, model::*};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::SourceTargetWorkV1,
};
pub(in crate::semantic::render::typescript) fn emit<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<ActualFactory<'f>, SourceTypeRenderErrorV1> {
    validation::check(input, owner)?;
    let nodes = private_hash::plan(input, owner)?;
    let (roles, text, type_label) = source::emit(input, &nodes, owner)?;
    artifacts::collect(input, &roles, text, type_label, &nodes, owner)
}
