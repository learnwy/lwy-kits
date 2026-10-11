//! `edit_document` keeps a user's file safe: malformed input is never overwritten, unknown keys
//! survive an edit, a no-op edit writes nothing, and failures leave no temporary file. The tests
//! use YAML through `serde_yaml::Value` as the caller's format.

use lwy_fs::{EditError, EditOptions, Existing, edit_document};
use serde_yaml::{Mapping, Value};
use std::path::Path;

type Parsed = Result<Value, String>;

fn parse_yaml(existing: Existing<'_>) -> Parsed {
    match existing {
        Existing::Missing => Ok(Value::Mapping(Mapping::new())),
        Existing::Text(text) if text.trim().is_empty() => Ok(Value::Mapping(Mapping::new())),
        Existing::Text(text) => serde_yaml::from_str(text).map_err(|e| e.to_string()),
    }
}

fn set_owned(value: &str) -> impl FnOnce(&mut Value) -> Result<bool, String> + '_ {
    move |doc| {
        let map = doc.as_mapping_mut().ok_or("not a mapping")?;
        let key = Value::from("owned");
        if map.get(&key).and_then(Value::as_str) == Some(value) {
            return Ok(false);
        }
        map.insert(key, Value::from(value));
        Ok(true)
    }
}

fn render(doc: &Value) -> Result<String, String> {
    serde_yaml::to_string(doc).map_err(|e| e.to_string())
}

fn temp_files(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".lwytmp"))
        .collect()
}

#[test]
fn malformed_input_is_an_error_and_the_original_bytes_survive() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    let original = "user: [unclosed\nkeep: me\n";
    std::fs::write(&path, original).unwrap();

    let result = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    );

    assert!(matches!(result, Err(EditError::Parse { .. })), "{result:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    assert!(temp_files(dir.path()).is_empty());
}

#[test]
fn an_edit_keeps_the_keys_the_caller_does_not_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, "theirs: 1\nnested:\n  deep: true\n").unwrap();

    let written = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    )
    .unwrap();

    assert!(written);
    let doc: Value = serde_yaml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(doc["theirs"], Value::from(1));
    assert_eq!(doc["nested"]["deep"], Value::from(true));
    assert_eq!(doc["owned"], Value::from("x"));
}

#[test]
fn a_missing_file_goes_to_the_parser_which_decides() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new").join("settings.yaml");

    let created = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    )
    .unwrap();
    assert!(created);
    assert!(path.exists());

    let required = dir.path().join("required.yaml");
    let refused = edit_document(
        &required,
        EditOptions::default(),
        |existing| match existing {
            Existing::Missing => Err("required file is missing".to_string()),
            Existing::Text(text) => parse_yaml(Existing::Text(text)),
        },
        set_owned("x"),
        render,
    );
    assert!(matches!(refused, Err(EditError::Parse { .. })));
    assert!(!required.exists());
}

#[test]
fn a_no_op_edit_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    // Formatting the renderer would change: if anything were written, these bytes would differ.
    let original = "owned:    x   # a comment the renderer would drop\n";
    std::fs::write(&path, original).unwrap();

    let written = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    )
    .unwrap();

    assert!(!written);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn a_failed_edit_or_an_oversize_file_leaves_the_file_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, "- a list, not a mapping\n").unwrap();
    let failed = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    );
    assert!(matches!(failed, Err(EditError::Edit(_))));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "- a list, not a mapping\n"
    );

    let limited = EditOptions {
        max_bytes: Some(4),
        ..EditOptions::default()
    };
    let too_large = edit_document(&path, limited, parse_yaml, set_owned("x"), render);
    assert!(matches!(
        too_large,
        Err(EditError::TooLarge {
            len: 24,
            max: 4,
            ..
        })
    ));
    assert!(temp_files(dir.path()).is_empty());
}

#[cfg(unix)]
#[test]
fn the_written_file_gets_the_requested_mode() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("secret.yaml");
    let private = EditOptions {
        mode: Some(0o600),
        ..EditOptions::default()
    };
    edit_document(&path, private, parse_yaml, set_owned("x"), render).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn errors_name_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, "a: [\n").unwrap();
    let error = edit_document(
        &path,
        EditOptions::default(),
        parse_yaml,
        set_owned("x"),
        render,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("settings.yaml"), "{error}");
}
