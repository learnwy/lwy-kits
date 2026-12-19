//! Golden test: from a copy of lwy's `design/strings.json`, the generator reproduces lwy's
//! committed `shell-strings.ts` byte for byte. Both files are fixtures in this crate; the test
//! never reads lwy.

use lwy_i18n::check::stale;
use lwy_i18n::{Catalog, Project};
use std::path::Path;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/shell");
const CATALOG: &str = "design/strings.json";
const OUTPUT: &str = "web/packages/console/src/shell-strings/shell-strings.ts";

fn project() -> Project {
    let files = vec![CATALOG.to_owned(), OUTPUT.to_owned()];
    Project::load(&Path::new(FIXTURE).join("i18n.toml"), files).expect("the fixture manifest loads")
}

#[test]
fn reproduces_the_shell_module_byte_for_byte() {
    let project = project();
    let plan = project.plan().expect("the shell catalog is valid");
    assert_eq!(plan.outputs.len(), 1);
    let expected = project
        .read(OUTPUT)
        .expect("the expected module is a fixture");
    let actual = &plan.outputs[0].text;
    if *actual != expected {
        let line = actual
            .lines()
            .zip(expected.lines())
            .position(|(a, e)| a != e)
            .map_or_else(|| "length".to_owned(), |i| format!("line {}", i + 1));
        panic!("generated module differs from the golden file at {line}");
    }
    assert!(stale(&project, &plan).is_empty());
}

#[test]
fn the_version_1_catalog_parses_as_version_2() {
    let text = project().read(CATALOG).unwrap();
    let catalog = Catalog::parse(&text).unwrap();
    assert_eq!(catalog.version, 1);
    assert_eq!(catalog.source, "en");
    assert!(catalog.entries.len() > 100);
    assert!(catalog.entries.iter().all(|e| e.texts.len() == 2));
}
