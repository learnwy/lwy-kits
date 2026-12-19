//! Genuine public binder families, selected in dependency order.
mod assembly;
mod model;
mod scalar;
mod shapes;
mod support;
mod syntax;
pub(in crate::semantic::render::typescript) use assembly::{
    declarations, profile, registrations, registrations_with_codecs, registrations_with_codecs_v2,
    selection_types as codec_selection_types, selection_types_v2 as codec_selection_types_v2,
    tuple_names,
};
pub(in crate::semantic::render::typescript) use model::*;
pub(in crate::semantic::render::typescript) use shapes::binding_type;
pub(in crate::semantic::render::typescript) use shapes::{
    case as builtin_case, check_operation, debug_grants, debug_list, helper,
    member as builtin_member, supports_validation,
};
pub(in crate::semantic::render::typescript) use support::binding_type as support_binding_type;
pub(in crate::semantic::render::typescript) use support::{
    RepresentationUse, binding as image_binding, representation as image_representation,
    type_name as image_type_name,
};
pub(in crate::semantic::render::typescript) use syntax::integer_kind;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tuple_tests;
