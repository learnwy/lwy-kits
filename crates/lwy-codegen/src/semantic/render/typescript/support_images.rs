//! Runtime images retain their admitted references and separate result-only views.
mod model;
mod plan;
pub(super) use model::*;
#[cfg(test)]
pub(super) use plan::plan;
pub(super) use plan::{plan_for_codec_runtime, plan_with_codec_support};

mod codec;
pub(super) use codec::{apply as apply_codec_runtime, member as codec_member};
mod aliases;
pub(super) use aliases::graph_alias;

#[cfg(test)]
mod tests;
