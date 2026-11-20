//! Closed source case order shared by semantic obligations and native family adapters.
use crate::semantic::graph::TypeShape;

pub(in crate::semantic::render::typescript) enum BuiltinSum {
    Option,
    Nullable,
    Presence,
    Result,
    Outcome,
}
impl BuiltinSum {
    pub(in crate::semantic::render::typescript) fn cases(&self) -> &'static [&'static str] {
        match self {
            Self::Option => &["none", "some"],
            Self::Nullable => &["null", "value"],
            Self::Presence => &["absent", "present"],
            Self::Result => &["ok", "err"],
            Self::Outcome => &[
                "success",
                "failure",
                "denied",
                "cancelled",
                "deadline",
                "unavailable",
            ],
        }
    }
}
pub(in crate::semantic::render::typescript) fn required(
    shape: &TypeShape,
) -> &'static [&'static str] {
    match shape {
        TypeShape::Option(_) => BuiltinSum::Option.cases(),
        TypeShape::Nullable(_) => BuiltinSum::Nullable.cases(),
        TypeShape::Presence(_) => BuiltinSum::Presence.cases(),
        TypeShape::Result { .. } => BuiltinSum::Result.cases(),
        TypeShape::Outcome { .. } => BuiltinSum::Outcome.cases(),
        _ => &[],
    }
}
