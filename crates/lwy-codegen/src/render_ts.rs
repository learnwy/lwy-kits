//! [`Decl`]s → one TypeScript module of `export interface`s and string-literal unions.
//!
//! A struct is an interface whose optional keys are `key?:`; an enum is a frozen value list
//! (`<camelName>Values`) and the union type of its members, so a consumer can both narrow a
//! string and iterate the closed set. A tagged union is one interface per alternative
//! (`<Name><Tag>`, the tag a string literal) and the union type of those interfaces.

use crate::model::{Case, Constant, Decl, Field, Ty};
use crate::naming::{case_type, doc_lines, lower_first, ts_string};

/// The TypeScript spelling of a type.
pub fn ts_type(ty: &Ty) -> String {
    match ty {
        Ty::String => "string".into(),
        Ty::Bool => "boolean".into(),
        Ty::Int | Ty::Int64 | Ty::UInt64 | Ty::Float => "number".into(),
        Ty::Json => "unknown".into(),
        Ty::Array(inner) => match inner.as_ref() {
            Ty::Nullable(_) => format!("({})[]", ts_type(inner)),
            other => format!("{}[]", ts_type(other)),
        },
        Ty::Map(inner) => format!("Record<string, {}>", ts_type(inner)),
        Ty::Named(name) => name.clone(),
        Ty::Nullable(inner) => format!("{} | null", ts_type(inner)),
    }
}

fn jsdoc(doc: &str, indent: &str) -> String {
    if !doc.contains('\n') {
        return format!("{indent}/** {doc} */\n");
    }
    format!(
        "{indent}/**\n{}{indent} */\n",
        doc_lines(doc, indent, " * ")
    )
}

fn field(out: &mut String, f: &Field) {
    if let Some(doc) = &f.doc {
        out.push_str(&jsdoc(doc, "  "));
    }
    let optional = if f.required { "" } else { "?" };
    out.push_str(&format!(
        "  {}{optional}: {};\n",
        key(&f.wire),
        ts_type(&f.ty)
    ));
}

/// A property key: bare when it is an identifier, quoted otherwise.
fn key(wire: &str) -> String {
    if wire.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !wire.starts_with(|c: char| c.is_ascii_digit())
    {
        wire.to_owned()
    } else {
        ts_string(wire)
    }
}

/// Render the module. `header` is the comment block's text (without comment markers): who
/// generated the file and that it must not be edited.
pub fn render(header: &str, constants: &[Constant], decls: &[Decl]) -> String {
    let mut out = doc_lines(header, "", "// ");
    for constant in constants {
        out.push('\n');
        out.push_str(&jsdoc(&constant.doc, ""));
        out.push_str(&format!(
            "export const {} = {} as const;\n",
            constant.ts_name,
            ts_string(&constant.value)
        ));
    }
    for decl in decls {
        out.push('\n');
        match decl {
            Decl::Struct { name, doc, fields } => {
                if let Some(doc) = doc {
                    out.push_str(&jsdoc(doc, ""));
                }
                out.push_str(&format!("export interface {name} {{\n"));
                for f in fields {
                    field(&mut out, f);
                }
                out.push_str("}\n");
            }
            Decl::Enum {
                name,
                doc,
                variants,
            } => {
                let values = format!("{}Values", lower_first(name));
                out.push_str(&jsdoc(&format!("Every `{name}`, in contract order."), ""));
                out.push_str(&format!("export const {values} = [\n"));
                for v in variants {
                    if let Some(doc) = &v.doc {
                        out.push_str(&jsdoc(doc, "  "));
                    }
                    out.push_str(&format!("  {},\n", ts_string(&v.wire)));
                }
                out.push_str("] as const;\n");
                if let Some(doc) = doc {
                    out.push_str(&jsdoc(doc, ""));
                }
                out.push_str(&format!(
                    "export type {name} = (typeof {values})[number];\n"
                ));
            }
            Decl::Union {
                name,
                doc,
                tag,
                cases,
            } => union(&mut out, name, doc.as_deref(), tag, cases),
        }
    }
    out
}

/// One interface per alternative, its tag a literal type, then the union of them; a consumer
/// narrows by comparing the tag.
fn union(out: &mut String, name: &str, doc: Option<&str>, tag: &str, cases: &[Case]) {
    for case in cases {
        let case_name = case_type(name, &case.tag);
        if let Some(doc) = &case.doc {
            out.push_str(&jsdoc(doc, ""));
        }
        out.push_str(&format!("export interface {case_name} {{\n"));
        out.push_str(&format!("  {}: {};\n", key(tag), ts_string(&case.tag)));
        for f in &case.fields {
            field(out, f);
        }
        out.push_str("}\n\n");
    }
    if let Some(doc) = doc {
        out.push_str(&jsdoc(doc, ""));
    }
    let members: Vec<String> = cases.iter().map(|c| case_type(name, &c.tag)).collect();
    out.push_str(&format!("export type {name} = {};\n", members.join(" | ")));
}

#[cfg(test)]
mod tests {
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
}
