//! [`Decl`]s → one Swift file of `Codable` structs and `String` raw-value enums.
//!
//! Properties are camelCase with `CodingKeys` mapping the wire names; optional fields are
//! Swift optionals (decoded when absent, omitted when `nil`); "any JSON" is the bundle's
//! [`SwiftOptions::json_type`], emitted only when a field uses it. Constants sit on a
//! caseless namespace enum. A tagged union is one struct per alternative (`<Name><Tag>`, without
//! the tag) and an enum with one associated-value case each, coded through the tag key.

use crate::model::{Constant, Decl, Field, Ty};
use crate::naming::{camel, case_type, doc_lines, swift_ident, swift_string};

/// Per-file choices.
pub struct SwiftOptions<'a> {
    /// The comment block's text: who generated the file and that it must not be edited.
    pub header: &'a str,
    /// The caseless enum that carries the constants (`HostWire`).
    pub namespace: &'a str,
    /// The name of the "any JSON" type (`JSONValue`).
    pub json_type: &'a str,
}

/// The Swift spelling of a type.
pub fn swift_type(ty: &Ty, json: &str) -> String {
    match ty {
        Ty::String => "String".into(),
        Ty::Bool => "Bool".into(),
        Ty::Int => "Int".into(),
        Ty::Int64 => "Int64".into(),
        Ty::UInt64 => "UInt64".into(),
        Ty::Float => "Double".into(),
        Ty::Json => json.into(),
        Ty::Array(inner) => format!("[{}]", swift_type(inner, json)),
        Ty::Map(inner) => format!("[String: {}]", swift_type(inner, json)),
        Ty::Named(name) => name.clone(),
        Ty::Nullable(inner) => format!("{}?", swift_type(inner, json)),
    }
}

/// A field's property type: an optional key is a Swift optional too.
fn property_type(f: &Field, json: &str) -> String {
    let ty = swift_type(&f.ty, json);
    if f.required || ty.ends_with('?') {
        ty
    } else {
        format!("{ty}?")
    }
}

fn render_struct(out: &mut String, name: &str, doc: Option<&str>, fields: &[Field], json: &str) {
    if let Some(doc) = doc {
        out.push_str(&doc_lines(doc, "", "/// "));
    }
    out.push_str(&format!(
        "public struct {name}: Codable, Equatable, Sendable {{\n"
    ));
    for f in fields {
        if let Some(doc) = &f.doc {
            out.push_str(&doc_lines(doc, "    ", "/// "));
        }
        out.push_str(&format!(
            "    public let {}: {}\n",
            swift_ident(&camel(&f.wire)),
            property_type(f, json)
        ));
    }
    let params: Vec<String> = fields
        .iter()
        .map(|f| {
            let ty = property_type(f, json);
            let default = if ty.ends_with('?') { " = nil" } else { "" };
            format!("{}: {ty}{default}", camel(&f.wire))
        })
        .collect();
    out.push_str(&format!("\n    public init({}) {{\n", params.join(", ")));
    for f in fields {
        let property = camel(&f.wire);
        out.push_str(&format!(
            "        self.{property} = {}\n",
            swift_ident(&property)
        ));
    }
    out.push_str("    }\n");
    if fields.iter().any(|f| camel(&f.wire) != f.wire) {
        out.push_str("\n    private enum CodingKeys: String, CodingKey {\n");
        for f in fields {
            let property = swift_ident(&camel(&f.wire));
            if camel(&f.wire) == f.wire {
                out.push_str(&format!("        case {property}\n"));
            } else {
                out.push_str(&format!(
                    "        case {property} = {}\n",
                    swift_string(&f.wire)
                ));
            }
        }
        out.push_str("    }\n");
    }
    out.push_str("}\n");
}

const JSON_VALUE: &str = "public enum JSON_TYPE: Codable, Equatable, Sendable {
    case null
    case bool(Bool)
    case number(Double)
    case string(String)
    case array([JSON_TYPE])
    case object([String: JSON_TYPE])

    public init(from decoder: any Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            self = .null
        } else if let value = try? container.decode(Bool.self) {
            self = .bool(value)
        } else if let value = try? container.decode(Double.self) {
            self = .number(value)
        } else if let value = try? container.decode(String.self) {
            self = .string(value)
        } else if let value = try? container.decode([JSON_TYPE].self) {
            self = .array(value)
        } else {
            self = try .object(container.decode([String: JSON_TYPE].self))
        }
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .null: try container.encodeNil()
        case let .bool(value): try container.encode(value)
        case let .number(value): try container.encode(value)
        case let .string(value): try container.encode(value)
        case let .array(value): try container.encode(value)
        case let .object(value): try container.encode(value)
        }
    }
}
";

/// Render the file.
pub fn render(options: &SwiftOptions<'_>, constants: &[Constant], decls: &[Decl]) -> String {
    let json = options.json_type;
    let mut out = doc_lines(options.header, "", "// ");
    out.push_str("\nimport Foundation\n");
    if !constants.is_empty() {
        out.push_str(&format!(
            "\n/// Constants of this contract.\npublic enum {} {{\n",
            options.namespace
        ));
        for (index, constant) in constants.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            out.push_str(&doc_lines(&constant.doc, "    ", "/// "));
            out.push_str(&format!(
                "    public static let {} = {}\n",
                constant.swift_name,
                swift_string(&constant.value)
            ));
        }
        out.push_str("}\n");
    }
    for decl in decls {
        out.push('\n');
        match decl {
            Decl::Struct { name, doc, fields } => {
                render_struct(&mut out, name, doc.as_deref(), fields, json);
            }
            Decl::Enum {
                name,
                doc,
                variants,
            } => {
                if let Some(doc) = doc {
                    out.push_str(&doc_lines(doc, "", "/// "));
                }
                out.push_str(&format!(
                    "public enum {name}: String, Codable, CaseIterable, Sendable {{\n"
                ));
                for v in variants {
                    if let Some(doc) = &v.doc {
                        out.push_str(&doc_lines(doc, "    ", "/// "));
                    }
                    let case = swift_ident(&camel(&v.wire));
                    if camel(&v.wire) == v.wire {
                        out.push_str(&format!("    case {case}\n"));
                    } else {
                        out.push_str(&format!("    case {case} = {}\n", swift_string(&v.wire)));
                    }
                }
                out.push_str("}\n");
            }
            Decl::Union {
                name,
                doc,
                tag,
                cases,
            } => {
                for case in cases {
                    render_struct(
                        &mut out,
                        &case_type(name, &case.tag),
                        case.doc.as_deref(),
                        &case.fields,
                        json,
                    );
                    out.push('\n');
                }
                crate::swift::swift_union::render(&mut out, name, doc.as_deref(), tag, cases);
            }
        }
    }
    let uses_json = decls.iter().any(Decl::uses_json);
    if uses_json {
        out.push_str("\n/// Any JSON value, for a contract field that carries arbitrary JSON.\n");
        out.push_str(&JSON_VALUE.replace("JSON_TYPE", json));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Variant;

    fn options() -> SwiftOptions<'static> {
        SwiftOptions {
            header: "Generated.\nDo not edit.",
            namespace: "Wire",
            json_type: "JSONValue",
        }
    }

    #[test]
    fn renders_codable_structs_with_coding_keys() {
        let decls = vec![Decl::Struct {
            name: "Status".into(),
            doc: Some("A status.".into()),
            fields: vec![
                Field {
                    wire: "can_control".into(),
                    doc: Some("May control.".into()),
                    ty: Ty::Bool,
                    required: true,
                },
                Field {
                    wire: "remaining_seconds".into(),
                    doc: None,
                    ty: Ty::UInt64,
                    required: true,
                },
                Field {
                    wire: "default".into(),
                    doc: None,
                    ty: Ty::Json,
                    required: false,
                },
            ],
        }];
        let text = render(&options(), &[], &decls);
        assert!(text.starts_with("// Generated.\n// Do not edit.\n\nimport Foundation\n"));
        assert!(
            text.contains("/// A status.\npublic struct Status: Codable, Equatable, Sendable {\n")
        );
        assert!(text.contains("    /// May control.\n    public let canControl: Bool\n"));
        assert!(text.contains("    public let `default`: JSONValue?\n"));
        assert!(text.contains(
            "    public init(canControl: Bool, remainingSeconds: UInt64, default: JSONValue? = nil) {\n"
        ));
        assert!(text.contains("        self.default = `default`\n"));
        assert!(text.contains("        case canControl = \"can_control\"\n"));
        assert!(text.contains("        case `default`\n"));
        assert!(text.contains("public enum JSONValue: Codable, Equatable, Sendable {"));
    }

    #[test]
    fn renders_raw_value_enums_and_constants() {
        let decls = vec![Decl::Enum {
            name: "Method".into(),
            doc: None,
            variants: vec![
                Variant {
                    wire: "store.get".into(),
                    doc: Some("Read.".into()),
                },
                Variant {
                    wire: "call".into(),
                    doc: None,
                },
            ],
        }];
        let constants = vec![Constant {
            ts_name: "P".into(),
            swift_name: "hostProtocol".into(),
            value: "lwy.host.v1".into(),
            doc: "The id.".into(),
        }];
        let text = render(&options(), &constants, &decls);
        assert!(text.contains("public enum Wire {\n    /// The id.\n    public static let hostProtocol = \"lwy.host.v1\"\n}\n"));
        assert!(text.contains("public enum Method: String, Codable, CaseIterable, Sendable {\n    /// Read.\n    case storeGet = \"store.get\"\n    case call\n}\n"));
        assert!(!text.contains("JSONValue"));
    }
}
