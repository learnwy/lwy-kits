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
        text.contains("        case \"daily\": self = try .daily(ScheduleDaily(from: decoder))\n")
    );
    assert!(text.contains(
        "        case let .daily(value):\n            try container.encode(\"daily\", forKey: .kind)\n            try value.encode(to: encoder)\n"
    ));
    assert!(!text.contains("JSONValue"));
}
