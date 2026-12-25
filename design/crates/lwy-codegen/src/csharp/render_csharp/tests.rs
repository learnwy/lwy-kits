use super::*;

#[test]
fn renders_records_enums_and_polymorphic_unions_for_system_text_json() {
    let constants = [Constant {
        ts_name: "API_VERSION".into(),
        swift_name: "apiVersion".into(),
        value: "v1".into(),
        doc: "Protocol version.".into(),
    }];
    let decls = [
        Decl::Enum {
            name: "RunState".into(),
            doc: Some("Execution state.".into()),
            variants: vec![
                Variant {
                    wire: "in-progress".into(),
                    doc: None,
                },
                Variant {
                    wire: "done".into(),
                    doc: None,
                },
            ],
        },
        Decl::Struct {
            name: "Status".into(),
            doc: Some("Node status.".into()),
            fields: vec![
                Field {
                    wire: "status".into(),
                    doc: None,
                    ty: Ty::Named("RunState".into()),
                    required: true,
                },
                Field {
                    wire: "detail".into(),
                    doc: None,
                    ty: Ty::String,
                    required: false,
                },
            ],
        },
        Decl::Union {
            name: "Schedule".into(),
            doc: None,
            tag: "kind".into(),
            cases: vec![
                Case {
                    tag: "daily".into(),
                    doc: None,
                    fields: vec![Field {
                        wire: "hour".into(),
                        doc: None,
                        ty: Ty::Int,
                        required: true,
                    }],
                },
                Case {
                    tag: "manual".into(),
                    doc: None,
                    fields: vec![],
                },
            ],
        },
    ];

    let rendered = render(
        &CSharpOptions {
            header: "Generated test file.",
            namespace: "LwyWindows.Core.Contracts",
            constants_class: "LwyConstants",
        },
        &constants,
        &decls,
    );

    assert!(rendered.contains("namespace LwyWindows.Core.Contracts;"));
    assert!(rendered.contains("public const string ApiVersion = \"v1\";"));
    assert!(rendered.contains("[JsonConverter(typeof(RunStateJsonConverter))]"));
    assert!(rendered.contains("\"in-progress\" => RunState.InProgress,"));
    // Member colliding with enclosing `Status` record is renamed `StatusValue` while keeping wire name.
    assert!(rendered.contains("[property: JsonPropertyName(\"status\")] RunState StatusValue,"));
    assert!(rendered.contains("[property: JsonPropertyName(\"detail\")] string? Detail = null"));
    assert!(rendered.contains("[JsonPolymorphic(TypeDiscriminatorPropertyName = \"kind\")]"));
    assert!(rendered.contains("[JsonDerivedType(typeof(ScheduleDaily), \"daily\")]"));
    assert!(rendered.contains("public sealed record ScheduleManual() : Schedule;"));
}
