use super::*;
use crate::model::Variant;

#[test]
fn renders_interfaces_unions_and_constants() {
    let decls = vec![
        Decl::Enum {
            name: "Code".into(),
            doc: Some("A code.".into()),
            variants: vec![
                Variant {
                    wire: "not_found".into(),
                    doc: None,
                },
                Variant {
                    wire: "it's".into(),
                    doc: Some("Odd.".into()),
                },
            ],
        },
        Decl::Struct {
            name: "Body".into(),
            doc: Some("Line one.\n\nLine two.".into()),
            fields: vec![
                Field {
                    wire: "code".into(),
                    doc: None,
                    ty: Ty::Named("Code".into()),
                    required: true,
                },
                Field {
                    wire: "x-y".into(),
                    doc: Some("Hyphen.".into()),
                    ty: Ty::Map(Box::new(Ty::Json)),
                    required: false,
                },
                Field {
                    wire: "list".into(),
                    doc: None,
                    ty: Ty::Array(Box::new(Ty::Nullable(Box::new(Ty::Int)))),
                    required: true,
                },
            ],
        },
    ];
    let constants = vec![Constant {
        ts_name: "PROTOCOL".into(),
        swift_name: "protocol".into(),
        value: "v1".into(),
        doc: "The protocol.".into(),
    }];
    let text = render("Generated.\nDo not edit.", &constants, &decls);
    assert!(text.starts_with("// Generated.\n// Do not edit.\n"));
    assert!(text.contains("export const PROTOCOL = 'v1' as const;"));
    assert!(text.contains(
        "export const codeValues = [\n  'not_found',\n  /** Odd. */\n  'it\\'s',\n] as const;"
    ));
    assert!(text.contains("export type Code = (typeof codeValues)[number];"));
    assert!(text.contains("/**\n * Line one.\n *\n * Line two.\n */\nexport interface Body {"));
    assert!(text.contains("  code: Code;\n"));
    assert!(text.contains("  /** Hyphen. */\n  'x-y'?: Record<string, unknown>;\n"));
    assert!(text.contains("  list: (number | null)[];\n"));
}

#[test]
fn renders_a_tagged_union_as_tagged_interfaces() {
    let decls = vec![Decl::Union {
        name: "Findings".into(),
        doc: Some("The findings.".into()),
        tag: "state".into(),
        cases: vec![
            Case {
                tag: "absent".into(),
                doc: Some("None yet.".into()),
                fields: vec![Field {
                    wire: "path".into(),
                    doc: None,
                    ty: Ty::String,
                    required: true,
                }],
            },
            Case {
                tag: "not-read".into(),
                doc: None,
                fields: vec![],
            },
        ],
    }];
    let text = render("Generated.", &[], &decls);
    assert!(text.contains(
        "/** None yet. */\nexport interface FindingsAbsent {\n  state: 'absent';\n  path: string;\n}\n"
    ));
    assert!(text.contains("export interface FindingsNotRead {\n  state: 'not-read';\n}\n"));
    assert!(text.contains(
        "/** The findings. */\nexport type Findings = FindingsAbsent | FindingsNotRead;\n"
    ));
}
