//! Finite original H shapes and case order, independent of emitted helper metadata.
use super::*;
pub(super) fn select(
    kind: BindingConstructorKindV1,
    tag: bool,
) -> (
    &'static str,
    TypeShape,
    &'static [(&'static str, bool)],
    RenderSymbolId,
) {
    let mut tag_symbol = frame();
    tag_symbol.kind = DeclarationKind::Enum;
    tag_symbol.declaration_path = vec!["HTagChoice".into()];
    let tag_cases: Vec<_> = ["red", "green", "blue"]
        .into_iter()
        .map(|name| EnumCase {
            name: name.into(),
            wire_name: name.into(),
            constructor_visibility: Visibility::Public,
        })
        .collect();
    let (label, shape, cases): (_, _, &[(&str, bool)]) = if tag {
        (
            "HTagChoice",
            TypeShape::Enum {
                identity: ConcreteTypeIdentity {
                    declaration: tag_symbol.clone(),
                    type_arguments: vec![],
                    const_arguments: vec![],
                    argument_order: vec![],
                },
                cases: tag_cases,
            },
            &[("red", false), ("green", false), ("blue", false)],
        )
    } else {
        match kind {
            BindingConstructorKindV1::Option => (
                "Option",
                TypeShape::Option(TypeId(17)),
                &[("none", false), ("some", true)],
            ),
            BindingConstructorKindV1::Nullable => (
                "Nullable",
                TypeShape::Nullable(TypeId(17)),
                &[("null", false), ("value", true)],
            ),
            BindingConstructorKindV1::Presence => (
                "Presence",
                TypeShape::Presence(TypeId(17)),
                &[("absent", false), ("present", true)],
            ),
            BindingConstructorKindV1::Result => (
                "Result",
                TypeShape::Result {
                    ok: TypeId(17),
                    error: TypeId(17),
                },
                &[("ok", true), ("err", true)],
            ),
            BindingConstructorKindV1::Outcome => (
                "Outcome",
                TypeShape::Outcome {
                    success: TypeId(17),
                    error: TypeId(17),
                },
                &[
                    ("success", true),
                    ("failure", true),
                    ("denied", false),
                    ("cancelled", false),
                    ("deadline", false),
                    ("unavailable", false),
                ],
            ),
            _ => panic!("ordinary sum fixture"),
        }
    };
    if matches!(kind, BindingConstructorKindV1::Outcome) {
        panic!("ordinary native projection fixture");
    }
    (label, shape, cases, tag_symbol)
}
