//! Top-level profile, codec and registration assembly for the binder families.
mod codec;
mod profile;
mod recursion;

pub(in crate::semantic::render::typescript) use codec::{selection_types, selection_types_v2};
pub(in crate::semantic::render::typescript) use profile::{declarations, profile, tuple_names};
pub(in crate::semantic::render::typescript) use recursion::{
    registrations, registrations_with_codecs, registrations_with_codecs_v2,
};
