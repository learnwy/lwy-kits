//! Codec source tests do not confer runtime, Source or complete worker qualification.
use super::super::super::{
    native_types::NativeNamespaces, text::*, tokens::Tokens,
};
use crate::semantic::render::typescript::support::test_support::Continue;
use super::*;
use crate::semantic::{
    codec_plan::*, graph::OriginId, render_control::*, target_resource::SourceTargetWorkV1,
};
use std::collections::BTreeMap;

fn render<'a>(run: impl FnOnce(&mut Tokens<'a>, &mut SourceTargetWorkV1<'_, '_>)) -> String {
    let mut request = crate::semantic::render::typescript::text::tests::request();
    request.limits.steps = 1_000_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 16,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut tokens = Tokens::new();
    run(&mut tokens, &mut owner);
    let tokens = tokens.finish();
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: OriginId(1),
        }],
        &mut owner,
    )
    .unwrap();
    String::from_utf8(text.bytes).unwrap()
}
#[test]
fn primitive_workers_use_original_context_ports_without_recursing_through_their_codec() {
    let text = render(|tokens, owner| {
        primitive_worker(
            tokens,
            "selectedCodec",
            "definition",
            "selectedPrimitive",
            &NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            owner,
        )
        .unwrap();
    });
    assert!(text.contains("scope.use(selectedPrimitive.encode)"));
    assert!(text.contains("scope.use(selectedPrimitive.fromJson)"));
    assert!(text.contains("encode.value(c,value,limits)"));
    assert!(text.contains("decode.value(c,bytes,limits)"));
    assert!(!text.contains("selectedCodec.encode"));
    assert!(!text.contains("Work.open"));
}
#[test]
fn zero_array_descriptor_preserves_the_never_edge_without_creating_a_value() {
    let descriptor_value = SchemaDescriptor {
        root: SchemaId(2),
        definitions: BTreeMap::from([
            (SchemaId(1), SchemaNode::Never),
            (
                SchemaId(2),
                SchemaNode::Array {
                    element: SchemaId(1),
                    length: Some(0),
                },
            ),
        ]),
    };
    let text = render(|tokens, owner| {
        descriptor(
            tokens,
            &descriptor_value,
            &NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            owner,
        )
        .unwrap()
    });
    assert!(text.contains("{kind:\"never\"}"));
    assert!(text.contains("{kind:\"array\",element:1,length:0n}"));
    assert!(!text.contains("as never"));
}
