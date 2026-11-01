//! Private declaration-stage syntax tests use synthetic resolved import names.
use super::super::test_support::Continue;
use super::super::{names::GraphName, representation::*, text::*};
use super::*;
use crate::semantic::render_control::*;
use crate::semantic::{graph::*, target_resource::SourceTargetWorkV1};
fn ports() -> StorageNames<'static> {
    StorageNames {
        root: "Value",
        owned: "Owned",
        token: "RuntimeToken",
        presence: "Presence",
        scalars: super::super::scalar_image::ScalarPorts {
            values: "Values",
            standard: "Standard",
        },
    }
}
#[test]
fn unit_declarations_use_the_selected_canonical_token_type() {
    let ir = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Scalar(ScalarStorage::UnitToken),
    };
    assert_eq!(emit(&ir, &[]), "export type Subject=Values.Unit;\n");
}
fn emit(ir: &TypeIr<'_>, names: &[GraphName]) -> String {
    let request = super::super::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let tokens = declaration_tokens(ir, "Subject", names, &ports(), &mut owner).unwrap();
    let output = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: ir.origin,
        }],
        &mut owner,
    )
    .unwrap();
    String::from_utf8(output.bytes).unwrap()
}
fn name(id: u32, local: &str) -> GraphName {
    GraphName {
        id: TypeId(id),
        local: local.into(),
        module: vec!["fixture".into()],
        artifact: "fixture.d.ts".into(),
        origin: OriginId(1),
    }
}
#[test]
fn optional_record_storage_wraps_presence_once_and_keeps_private_construction() {
    let identity = ConcreteTypeIdentity {
        declaration: super::super::test_support::frame(),
        type_arguments: vec![],
        const_arguments: vec![],
    };
    let fields = [
        RenderedField {
            name: "optional".into(),
            wire_name: "optional".into(),
            ty: TypeId(1),
            optional: true,
            visibility: Visibility::Public,
            origin: OriginId(1),
        },
        RenderedField {
            name: "required".into(),
            wire_name: "required".into(),
            ty: TypeId(2),
            optional: false,
            visibility: Visibility::Private,
            origin: OriginId(1),
        },
    ];
    let ir = TypeIr {
        id: TypeId(3),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Root(RootPayload::Record {
            identity: &identity,
            fields: &fields,
        }),
    };
    let text = emit(&ir, &[name(1, "Text"), name(2, "ExplicitPresence")]);
    assert!(text.contains("private constructor();"));
    assert!(text.contains("private readonly state:Value<{readonly \"optional\":Presence<Text>;readonly \"required\":ExplicitPresence;}>"));
    assert!(!text.contains("Presence<Presence<"));
}
#[test]
fn zero_length_array_does_not_resolve_or_store_its_uninhabited_element() {
    let ir = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Root(RootPayload::Array {
            element: TypeId(999),
            length: 0,
        }),
    };
    let text = emit(&ir, &[]);
    assert!(text.contains("Value<{readonly length:0;}>"));
    assert!(!text.contains("element"));
}
#[test]
fn exact_wide_scalars_and_range_components_do_not_use_number() {
    for kind in [ScalarKind::Int64, ScalarKind::UInt64, ScalarKind::Duration] {
        let ir = TypeIr {
            id: TypeId(1),
            origin: OriginId(1),
            derives: &[],
            storage: StorageIr::Scalar(scalar_storage(kind)),
        };
        let text = emit(&ir, &[]);
        assert!(
            text.starts_with("export type Subject=Values.Integer<")
                || text.starts_with("export type Subject=Values.Duration;")
        );
        assert!(!text.contains("number"));
    }
    let ir = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::Range {
            integer: TypeId(99),
        },
    };
    let text = emit(&ir, &[]);
    assert!(text.contains("readonly [bigint,bigint,bigint,boolean]"));
    assert!(!text.contains("number"));
}
#[test]
fn affine_outcome_retains_all_closed_cases_in_owned_storage() {
    let ir = TypeIr {
        id: TypeId(1),
        origin: OriginId(1),
        derives: &[],
        storage: StorageIr::OwnedSum(SumStorage::Outcome {
            value: TypeId(2),
            error: TypeId(3),
        }),
    };
    let text = emit(&ir, &[name(2, "TaskValue"), name(3, "ErrorValue")]);
    assert!(text.contains("state:Owned<"));
    for tag in [
        "success",
        "failure",
        "denied",
        "cancelled",
        "deadline",
        "unavailable",
    ] {
        assert!(text.contains(&format!("kind:\"{tag}\"")));
    }
    assert!(text.contains("\"value\":TaskValue"));
    assert!(text.contains("\"error\":ErrorValue"));
}
