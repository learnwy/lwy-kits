use super::super::tests::Sandbox;
use crate::check::unused;

const KIT: &str = r#"
[[kit]]
contract = "i18n/keys.json"
swift = "Sources/I18n/KitStringKey.swift"
swift_type = "KitStringKey"
sources = ["Sources/**/*.swift"]
"#;

#[test]
fn renders_the_enum_and_finds_keys_no_kit_source_names() {
    let sandbox = Sandbox::new(&[
        ("i18n/keys.json", r#"{"keys":["theme.system","menu.quit"]}"#),
        ("Sources/UI/Menu.swift", "Text(L.key(.themeSystem))\n"),
    ]);
    let project = sandbox.project(KIT);
    let plan = project.plan().unwrap();
    assert_eq!(plan.outputs[0].path, "Sources/I18n/KitStringKey.swift");
    assert!(
        plan.outputs[0]
            .text
            .contains("    case menuQuit = \"menu.quit\"\n")
    );
    assert!(plan.inputs.contains(&"i18n/keys.json".to_owned()));
    let found: Vec<String> = unused(&project, &plan)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("key `menu.quit` is named by no kit source"));
}

#[test]
fn rejects_bad_duplicate_and_colliding_keys_and_a_wrong_file_name() {
    let sandbox = Sandbox::new(&[(
        "i18n/keys.json",
        r#"{"keys":["Bad key","a.b","a.b","a-b"]}"#,
    )]);
    let manifest = KIT.replace("KitStringKey.swift", "Keys.swift");
    let errors = sandbox.project(&manifest).plan().unwrap_err();
    assert_eq!(errors.len(), 5, "{errors:#?}");
    assert!(errors[0].contains("ends in `StringKey.swift`"));
    assert!(errors[1].contains("`Bad key` does not match the key format"));
    assert!(errors[2].contains("`a.b` is listed twice"));
    assert!(
        errors
            .iter()
            .any(|e| e.contains("both become the Swift name `aB`"))
    );
}
