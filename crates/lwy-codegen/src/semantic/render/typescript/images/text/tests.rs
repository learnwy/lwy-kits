//! Synthetic declaration text tests; no compiler/source/image authority.
use super::*;

use crate::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, validate::RenderRejectCode,
};
use std::cell::Cell;
pub(in crate::semantic::render::typescript) fn request() -> TypeEmissionRequest {
    let digest = Digest("0".repeat(64));
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: Revision {
                component: "synthetic".into(),
                major: 1,
                minor: 0,
                patch: 0,
                content: digest.clone(),
            },
            nodes: vec![],
            roots: vec![],
            aliases: vec![],
        },
        dialect: Dialect::TypeScript,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: digest,
            entries: vec![],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 100,
            artifact_files: 10,
            artifact_bytes: 10000,
            steps: 100000,
        },
    }
}
struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
#[test]
fn literal_escaping_preserves_scalars_and_records_actual_utf8_spans() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let first = [TypeScriptTokenV1::StringLiteral("\0\"\\α\u{2028}")];
    let second = [TypeScriptTokenV1::StringLiteral("🦀")];
    let result = emit_typescript_declaration_text_with_work_v1(
        &[
            TypeScriptDeclarationV1 {
                tokens: &first,
                origin: OriginId(7),
            },
            TypeScriptDeclarationV1 {
                tokens: &second,
                origin: OriginId(9),
            },
        ],
        &mut work,
    )
    .unwrap();
    let text = std::str::from_utf8(&result.bytes).unwrap();
    let a = &result.spans[0];
    let b = &result.spans[1];
    assert_eq!(
        &text[a.start as usize..a.end as usize],
        "\"\\u0000\\\"\\\\α\\u2028\""
    );
    assert_eq!(&text[b.start as usize..b.end as usize], "\"🦀\"");
    assert_eq!(a.end, b.start);
    assert_eq!((a.origin, b.origin), (OriginId(7), OriginId(9)));
}
#[test]
fn syntax_injection_and_reserved_identifiers_are_rejected() {
    for bad in ["x;export", "class", "1field", ""] {
        let request = request();
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let tokens = [TypeScriptTokenV1::Identifier(bad)];
        let result = emit_typescript_declaration_text_with_work_v1(
            &[TypeScriptDeclarationV1 {
                tokens: &tokens,
                origin: OriginId(1),
            }],
            &mut work,
        );
        assert!(
            matches!(result, Err(SourceTypeRenderErrorV1::Rejected(e)) if e.code == RenderRejectCode::NameCollision)
        );
    }
}

#[test]
fn nested_markers_measure_real_utf8_bytes_without_changing_emitted_source() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let tokens = [
        TypeScriptTokenV1::CompilerSyntax("// 🦀\n"),
        TypeScriptTokenV1::SpanStart {
            label: 4,
            origin: OriginId(3),
        },
        TypeScriptTokenV1::CompilerSyntax("export function factory(){"),
        TypeScriptTokenV1::SpanStart {
            label: 8,
            origin: OriginId(9),
        },
        TypeScriptTokenV1::CompilerSyntax("return "),
        TypeScriptTokenV1::StringLiteral("α"),
        TypeScriptTokenV1::CompilerSyntax(";"),
        TypeScriptTokenV1::SpanEnd(8),
        TypeScriptTokenV1::CompilerSyntax("}"),
        TypeScriptTokenV1::SpanEnd(4),
    ];
    let actual = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: OriginId(3),
        }],
        &mut owner,
    )
    .unwrap();
    let source = std::str::from_utf8(&actual.bytes).unwrap();
    let outer = actual
        .marked_spans
        .iter()
        .find(|span| span.label == 4)
        .unwrap();
    let inner = actual
        .marked_spans
        .iter()
        .find(|span| span.label == 8)
        .unwrap();
    assert_eq!(
        &source[inner.span.start as usize..inner.span.end as usize],
        "return \"α\";"
    );
    assert_eq!(
        &source[outer.span.start as usize..outer.span.end as usize],
        "export function factory(){return \"α\";}"
    );
    assert_eq!(inner.span.origin, OriginId(9));
    assert_eq!(outer.span.start as usize, "// 🦀\n".len());
}

#[test]
fn malformed_or_duplicate_markers_never_return_a_partial_artifact() {
    use TypeScriptTokenV1::{CompilerSyntax as S, SpanEnd as End, SpanStart as Start};
    for tokens in [
        vec![End(1), S("x")],
        vec![
            Start {
                label: 1,
                origin: OriginId(1),
            },
            S("x"),
        ],
        vec![
            Start {
                label: 1,
                origin: OriginId(1),
            },
            S("x"),
            End(2),
        ],
        vec![
            Start {
                label: 1,
                origin: OriginId(1),
            },
            End(1),
        ],
        vec![
            Start {
                label: 1,
                origin: OriginId(1),
            },
            S("x"),
            End(1),
            Start {
                label: 1,
                origin: OriginId(2),
            },
            S("y"),
            End(1),
        ],
    ] {
        let request = request();
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        assert!(matches!(emit_typescript_declaration_text_with_work_v1(
            &[TypeScriptDeclarationV1 { tokens: &tokens, origin: OriginId(1) }], &mut owner,
        ), Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::ContractMismatch));
    }
}
#[test]
fn text_emission_preserves_prior_work_and_latched_control() {
    let mut request = request();
    request.limits.steps = 20;
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    for _ in 0..18 {
        work.unit().unwrap();
    }
    let tokens = [TypeScriptTokenV1::StringLiteral("abc")];
    let declarations = [TypeScriptDeclarationV1 {
        tokens: &tokens,
        origin: OriginId(1),
    }];
    assert!(
        matches!(emit_typescript_declaration_text_with_work_v1(&declarations, &mut work),
        Err(SourceTypeRenderErrorV1::Rejected(e)) if e.code == RenderRejectCode::Limit)
    );
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        emit_typescript_declaration_text_with_work_v1(&declarations, &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        emit_typescript_declaration_text_with_work_v1(&declarations, &mut work),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
