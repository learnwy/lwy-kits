//! Deterministic returned names, never guessed by the body backend.
use crate::semantic::{native_declarations::CSourceKeyCategoryV1, symbol::EmittedSymbol};
pub(super) fn name(image: u64, kind: char, id: u32) -> String {
    format!("lsc_{image:016x}_{kind}{id:08x}")
}
pub(super) fn symbol(name: String, header: &str) -> EmittedSymbol {
    EmittedSymbol {
        module: vec![],
        name,
        artifact: header.into(),
    }
}
pub(super) fn tag(category: CSourceKeyCategoryV1) -> char {
    use CSourceKeyCategoryV1::*;
    match category {
        Shape => 's',
        Signature => 'f',
        EffectSet => 'e',
        Operation => 'o',
        Code => 'c',
        FrameLayout => 'l',
        ChargeSchedule => 'q',
        Counter => 'n',
        SourceRevision => 'r',
        SourceDeclaration => 'd',
        Origin => 'g',
        ResourceKind => 'k',
        Plan => 'p',
        Component => 'm',
        Event => 'v',
        Slot => 't',
    }
}
