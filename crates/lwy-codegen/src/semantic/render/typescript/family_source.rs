//! Genuine public binder families, selected in dependency order.
mod binding_type;
mod builtin_cases;
mod codec;
mod model;
mod operations;
mod outcome;
mod profile;
mod protocols;
mod recursion;
mod scalar;
mod selection;
mod sums;
mod support;
mod syntax;
pub(super) use binding_type::binding_type;
pub(super) use builtin_cases::{case as builtin_case, member as builtin_member};
pub(super) use codec::selection_types as codec_selection_types;
pub(super) use codec::selection_types_v2 as codec_selection_types_v2;
pub(super) use model::*;
pub(super) use operations::{check_operation, helper, supports_validation};
pub(super) use profile::{declarations, profile, tuple_names};
pub(super) use protocols::{debug_grants, debug_list};
pub(super) use recursion::{
    registrations, registrations_with_codecs, registrations_with_codecs_v2,
};
pub(super) use support::binding_type as support_binding_type;
pub(super) use support::{
    RepresentationUse, binding as image_binding, representation as image_representation,
    type_name as image_type_name,
};
pub(super) use syntax::integer_kind;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tuple_tests;
