//! Runtime images retain their admitted references and separate result-only views.
mod model;
mod plan;
pub(in crate::semantic::render::typescript) use model::*;
#[cfg(test)]
pub(in crate::semantic::render::typescript) use plan::plan;
pub(in crate::semantic::render::typescript) use plan::{
    plan_for_codec_runtime, plan_with_codec_support,
};

mod codec;
pub(in crate::semantic::render::typescript) use codec::{
    apply as apply_codec_runtime, member as codec_member,
};
mod aliases;
pub(in crate::semantic::render::typescript) use aliases::graph_alias;

#[cfg(test)]
mod tests;
