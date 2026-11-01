//! Typed source regressions use synthetic metadata; no runtime/Source qualification.
use super::*;
use crate::semantic::render::typescript::{
    native_types::*, representation::*, test_support::Continue, text::*, tokens::Tokens,
};
use crate::semantic::{graph::*, render_control::*, target_resource::SourceTargetWorkV1};

fn source(types: &[NativeType<'_>]) -> String {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.steps = 4_000_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 16,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let input = FamilyInput {
        support: &[],
        types,
        namespaces: NativeNamespaces {
            runtime: "Runtime",
            values: "Values",
            standard: "Standard",
        },
        representations_name: "Representations",
    };
    let mut tokens = Tokens::new();
    super::declarations(&mut tokens, &input, 0, &mut owner).unwrap();
    profile(&mut tokens, &input, &mut owner).unwrap();
    registrations(&mut tokens, &input, &mut owner).unwrap();
    let tokens = tokens.finish();
    let result = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: OriginId(1),
        }],
        &mut owner,
    )
    .unwrap();
    String::from_utf8(result.bytes).unwrap()
}

#[test]
fn never_and_zero_array_use_genuine_declarations_without_an_inhabitant() {
    let never = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Scalar(ScalarStorage::Uninhabited),
    };
    let array = TypeIr {
        id: TypeId(2),
        origin: OriginId(2),
        derives: &[],
        storage: StorageIr::Root(RootPayload::Array {
            element: TypeId(1),
            length: 0,
        }),
    };
    let types = [
        NativeType {
            source: &array,
            name: "Empty",
            binding: "emptyBinding",
            wrapper: "unusedEmpty",
        },
        NativeType {
            source: &never,
            name: "Impossible",
            binding: "neverBinding",
            wrapper: "unusedNever",
        },
    ];
    let text = source(&types);
    assert!(text.contains("export type Impossible=never;"));
    assert!(text.contains("binder.never(profile.types[\"Impossible\"])"));
    assert!(text.contains("length:0n,element:r1.value.representation"));
    assert!(!text.contains("as never"));
}

#[test]
fn every_range_keeps_its_exact_integer_selection_and_type() {
    for kind in [
        ScalarKind::Int8,
        ScalarKind::Int16,
        ScalarKind::Int32,
        ScalarKind::Int64,
        ScalarKind::UInt8,
        ScalarKind::UInt16,
        ScalarKind::UInt32,
        ScalarKind::UInt64,
    ] {
        let integer = TypeIr {
            id: TypeId(1),
            origin: OriginId(1),
            derives: &[],
            storage: StorageIr::Scalar(scalar_storage(kind)),
        };
        let range = TypeIr {
            id: TypeId(2),
            origin: OriginId(2),
            derives: &[],
            storage: StorageIr::Range { integer: TypeId(1) },
        };
        let types = [
            NativeType {
                source: &range,
                name: "Sequence",
                binding: "rangeBinding",
                wrapper: "unusedRange",
            },
            NativeType {
                source: &integer,
                name: "Element",
                binding: "elementBinding",
                wrapper: "unusedElement",
            },
        ];
        let text = source(&types);
        let name = integer_kind(&scalar_storage(kind)).unwrap();
        assert!(text.contains(&format!("export type Sequence=Standard.Range<\"{name}\">;")));
        assert!(text.contains(&format!(
            "binder.range({{type:profile.types[\"Sequence\"],kind:\"{name}\"}})"
        )));
        assert!(!text.contains("Sequence=number"));
    }
}

#[test]
fn regex_child_uses_the_owner_store_selection_instead_of_an_owned_rep_cast() {
    let regex = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Scalar(ScalarStorage::RegexRoot),
    };
    let array = TypeIr {
        id: TypeId(2),
        origin: OriginId(2),
        derives: &[],
        storage: StorageIr::Root(RootPayload::Array {
            element: TypeId(1),
            length: 1,
        }),
    };
    let types = [
        NativeType {
            source: &array,
            name: "Patterns",
            binding: "arrayBinding",
            wrapper: "unusedArray",
        },
        NativeType {
            source: &regex,
            name: "Pattern",
            binding: "regexBinding",
            wrapper: "unusedRegex",
        },
    ];
    let text = source(&types);
    assert!(text.contains("selectedRegex.value.stored(profile.types[\"Pattern\"].type)"));
    assert!(text.contains("r1.value.define(regexBinding.value.storedRepresentation)"));
    assert!(text.contains("element:r1.value.representation"));
    assert!(text.contains("readonly \"Pattern\":Runtime.ValueRepresentationV1<Pattern>"));
}

#[test]
fn ordinary_outcome_keeps_all_six_cases_and_its_original_type_ref() {
    let flag = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Scalar(ScalarStorage::Boolean),
    };
    let outcome = TypeIr {
        id: TypeId(2),
        origin: OriginId(2),
        derives: &[],
        storage: StorageIr::Root(RootPayload::Sum(SumStorage::Outcome {
            value: TypeId(1),
            error: TypeId(1),
        })),
    };
    let types = [
        NativeType {
            source: &outcome,
            name: "Decision",
            binding: "outcomeBinding",
            wrapper: "outcomeWrapper",
        },
        NativeType {
            source: &flag,
            name: "Flag",
            binding: "flagBinding",
            wrapper: "unusedFlag",
        },
    ];
    let text = source(&types);
    assert!(text.contains("export class Decision{#root:"));
    assert!(text.contains("binder.nominalSum<Decision,"));
    assert!(text.contains("type:profile.types[\"Decision\"],wrapper:outcomeWrapper"));
    for name in [
        "success",
        "failure",
        "denied",
        "cancelled",
        "deadline",
        "unavailable",
    ] {
        assert!(text.contains(&format!("name:\"{name}\",fields:[")));
    }
    assert!(!text.contains("Decision=Standard.ResultValue"));
}
