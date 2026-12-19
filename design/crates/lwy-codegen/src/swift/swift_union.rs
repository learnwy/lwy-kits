//! A tagged union → a Swift enum whose cases carry the alternative's struct. Decoding reads the
//! tag, then the alternative's struct from the same object; encoding writes both into it, so the
//! wire keeps serde's internally tagged shape.

use crate::model::Case;
use crate::naming::{camel, case_type, doc_lines, swift_ident, swift_string};

/// Append the enum of a union whose alternatives' structs were rendered already.
pub(crate) fn render(out: &mut String, name: &str, doc: Option<&str>, tag: &str, cases: &[Case]) {
    if let Some(doc) = doc {
        out.push_str(&doc_lines(doc, "", "/// "));
    }
    out.push_str(&format!(
        "public enum {name}: Codable, Equatable, Sendable {{\n"
    ));
    for case in cases {
        if let Some(doc) = &case.doc {
            out.push_str(&doc_lines(doc, "    ", "/// "));
        }
        out.push_str(&format!(
            "    case {}({})\n",
            swift_ident(&camel(&case.tag)),
            case_type(name, &case.tag)
        ));
    }
    let key = swift_ident(&camel(tag));
    let raw = if camel(tag) == tag {
        String::new()
    } else {
        format!(" = {}", swift_string(tag))
    };
    out.push_str(&format!(
        "\n    private enum TagKey: String, CodingKey {{\n        case {key}{raw}\n    }}\n"
    ));
    out.push_str("\n    public init(from decoder: any Decoder) throws {\n");
    out.push_str("        let container = try decoder.container(keyedBy: TagKey.self)\n");
    out.push_str(&format!(
        "        switch try container.decode(String.self, forKey: .{key}) {{\n"
    ));
    for case in cases {
        out.push_str(&format!(
            "        case {}: self = try .{}({}(from: decoder))\n",
            swift_string(&case.tag),
            swift_ident(&camel(&case.tag)),
            case_type(name, &case.tag)
        ));
    }
    out.push_str(&format!(
        "        case let other:\n            throw DecodingError.dataCorruptedError(\n                forKey: .{key}, in: container, debugDescription: \"unknown {name} tag \\(other)\"\n            )\n"
    ));
    out.push_str("        }\n    }\n");
    out.push_str("\n    public func encode(to encoder: any Encoder) throws {\n");
    out.push_str("        var container = encoder.container(keyedBy: TagKey.self)\n");
    out.push_str("        switch self {\n");
    for case in cases {
        out.push_str(&format!(
            "        case let .{}(value):\n            try container.encode({}, forKey: .{key})\n            try value.encode(to: encoder)\n",
            swift_ident(&camel(&case.tag)),
            swift_string(&case.tag)
        ));
    }
    out.push_str("        }\n    }\n}\n");
}

#[cfg(test)]
mod tests {
    use crate::model::{Case, Decl, Field, Ty};
    use crate::swift::render_swift::{SwiftOptions, render};

    #[test]
    fn renders_a_tagged_union_as_an_enum_over_case_structs() {
        let decls = vec![Decl::Union {
            name: "Schedule".into(),
            doc: Some("When a job runs.".into()),
            tag: "kind".into(),
            cases: vec![
                Case {
                    tag: "daily".into(),
                    doc: Some("Every day.".into()),
                    fields: vec![Field {
                        wire: "hour".into(),
                        doc: None,
                        ty: Ty::Int,
                        required: true,
                    }],
                },
                Case {
                    tag: "default".into(),
                    doc: None,
                    fields: vec![],
                },
            ],
        }];
        let options = SwiftOptions {
            header: "Generated.",
            namespace: "Wire",
            json_type: "JSONValue",
        };
        let text = render(&options, &[], &decls);
        assert!(text.contains(
            "/// Every day.\npublic struct ScheduleDaily: Codable, Equatable, Sendable {\n    public let hour: Int\n"
        ));
        assert!(text.contains("public struct ScheduleDefault: Codable, Equatable, Sendable {\n"));
        assert!(text.contains(
            "/// When a job runs.\npublic enum Schedule: Codable, Equatable, Sendable {\n    /// Every day.\n    case daily(ScheduleDaily)\n    case `default`(ScheduleDefault)\n"
        ));
        assert!(text.contains("        case kind\n"));
        assert!(
            text.contains(
                "        case \"daily\": self = try .daily(ScheduleDaily(from: decoder))\n"
            )
        );
        assert!(text.contains(
            "        case let .daily(value):\n            try container.encode(\"daily\", forKey: .kind)\n            try value.encode(to: encoder)\n"
        ));
        assert!(!text.contains("JSONValue"));
    }
}
