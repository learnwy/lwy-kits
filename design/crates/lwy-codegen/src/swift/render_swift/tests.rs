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
    assert!(text.contains("/// A status.\npublic struct Status: Codable, Equatable, Sendable {\n"));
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
