use super::*;
use crate::audit::audit;
use crate::check::{check, stale, unused};
use crate::files::{Written, write_output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A throwaway repository: files written under a fresh temporary directory.
pub(super) struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    pub(super) fn new(files: &[(&str, &str)]) -> Sandbox {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "lwy-i18n-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Sandbox { root }
    }

    pub(super) fn project(&self, manifest: &str) -> Project {
        std::fs::write(self.root.join(MANIFEST), manifest).unwrap();
        let mut files = Vec::new();
        collect(&self.root, "", &mut files);
        Project::load(&self.root.join(MANIFEST), files).unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn collect(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if entry.file_type().unwrap().is_dir() {
            collect(&entry.path(), &rel, out);
        } else {
            out.push(rel);
        }
    }
    out.sort();
}

const PAGE: &str = r#"{"version":2,"source":"en","languages":["en","zh-Hans"],
  "strings":{"loading":{"en":"Loading…","zh-Hans":"加载中…"}}}"#;
const FEATURE: &str = r#"{"version":2,"source":"en","languages":["en","zh-Hans"],
  "include":["../i18n/page.strings.json"],
  "strings":{"plan":{"en":"Plan","zh-Hans":"计划"},
             "count":{"en":"{n} worktrees","zh-Hans":"{n} 个工作树","params":{"n":"int"}},
             "dynamic":{"en":"Runtime","zh-Hans":"运行时","keep":true}}}"#;
const WEB: &str = "[[web]]\ncatalogs = [\"src/**/*.strings.json\"]\nsources = [\"src/**/*.tsx\"]\n";

#[test]
fn web_dictionaries_import_their_includes_and_check_clean_after_generate() {
    let sandbox = Sandbox::new(&[
        ("src/i18n/page.strings.json", PAGE),
        ("src/feature/feature.strings.json", FEATURE),
        (
            "src/feature/feature.tsx",
            "t('plan'); t('count'); t('loading');\n",
        ),
    ]);
    let project = sandbox.project(WEB);
    let plan = project.plan().unwrap();
    let paths: Vec<&str> = plan.outputs.iter().map(|o| o.path.as_str()).collect();
    assert_eq!(
        paths,
        ["src/feature/feature.strings.ts", "src/i18n/page.strings.ts"]
    );
    let feature = &plan.outputs[0].text;
    assert!(
        feature.contains("import { pageMessages } from '@/i18n/page.strings';\n"),
        "{feature}"
    );
    assert!(
        feature.contains(
            "export const featureMessages = {\n  ...pageMessages,\n  \
             \"plan\": { \"en\": \"Plan\", \"zh-Hans\": \"计划\" },\n"
        ),
        "{feature}"
    );
    assert!(feature.contains("export type FeatureMessageKey = keyof typeof featureMessages;"));
    assert_eq!(stale(&project, &plan).len(), 2, "nothing is generated yet");
    for output in &plan.outputs {
        assert_eq!(write_output(&project, output), Ok(Written::Wrote));
        assert_eq!(write_output(&project, output), Ok(Written::UpToDate));
    }
    let findings = check(&project, &plan);
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn unused_keys_fail_unless_kept() {
    let sandbox = Sandbox::new(&[
        ("src/i18n/page.strings.json", PAGE),
        ("src/feature/feature.strings.json", FEATURE),
        ("src/feature/feature.tsx", "t('plan');\n"),
    ]);
    let project = sandbox.project(WEB);
    let plan = project.plan().unwrap();
    let found: Vec<String> = unused(&project, &plan)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("key `count` is used by no source"));
    assert!(found[1].starts_with("src/i18n/page.strings.json: key `loading`"));
}

#[test]
fn id_has_one_owner_per_module_and_includes_must_be_catalogs() {
    // The page catalog already owns id `loading`; defining it again in the include closure is an
    // error because the dotted id, not the English text, is the lookup key.
    let dup = r#"{"version":2,"source":"en","languages":["en","zh-Hans"],
      "include":["../i18n/page.strings.json"],
      "strings":{"loading":{"en":"Reload","zh-Hans":"重新加载"}}}"#;
    let sandbox = Sandbox::new(&[
        ("src/i18n/page.strings.json", PAGE),
        ("src/feature/feature.strings.json", dup),
        (
            "src/other.strings.json",
            &FEATURE.replace("../i18n/page", "missing"),
        ),
    ]);
    let errors = sandbox.project(WEB).plan().unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:#?}");
    assert!(
        errors
            .iter()
            .any(|e| e.contains("id `loading` is defined by")),
        "{errors:#?}"
    );
    assert!(
        errors
            .iter()
            .any(|e| e.contains("include `missing.strings.json` is not a web catalog"))
    );
}

#[test]
fn web_catalogs_need_the_strings_suffix_and_chinese() {
    let sandbox = Sandbox::new(&[
        ("src/a.json", PAGE),
        (
            "src/b.strings.json",
            r#"{"version":2,"source":"en","languages":["en"],"strings":{}}"#,
        ),
    ]);
    let errors = sandbox
        .project("[[web]]\ncatalogs = [\"src/*.json\"]\n")
        .plan()
        .unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:#?}");
    assert!(errors[0].contains("src/a.json: a web catalog is named"));
    assert!(errors[1].contains("needs `zh-Hans` text"));
}

const APPLE_CATALOG: &str = r#"{"version":2,"source":"en","languages":["en","zh-Hans"],
  "strings":{"group.manage":{"en":"Manage","zh-Hans":"管理","apple":"workspace.manage"},
             "menu.quit":{"en":"Quit","zh-Hans":"退出"}}}"#;
const PACKAGE: &str = "[[features]]\nid = \"menu-bar-manager\"\ntitle = { en = \"Menu Bar\", zh-Hans = \"菜单栏\" }\n";
const APPLE: &str = r#"
[[apple]]
catalogs = ["design/strings.json"]
xcstrings = "app/Localizable.xcstrings"
swift = "app/AppStringKeys.swift"
swift_type = "AppStrings"
titles = true
aliases = { "menuBarManager.title" = "feature.menu-bar-manager" }
contracts = ["kit/keys.json"]
sources = ["app/**/*.swift"]

[[apple.infoplist]]
catalogs = ["app/info.strings.json"]
output = "app/InfoPlist.xcstrings"

[[titles]]
sources = ["packages/*/package.toml"]
"#;
const INFO: &str = r#"{"version":2,"source":"en","languages":["en","zh-Hans"],
  "strings":{"bundle.name":{"en":"lwy","zh-Hans":"lwy","apple":"CFBundleDisplayName"}}}"#;

#[test]
fn apple_outputs_carry_catalogs_titles_and_aliases_and_satisfy_contracts() {
    let sandbox = Sandbox::new(&[
        ("design/strings.json", APPLE_CATALOG),
        ("packages/menu/package.toml", PACKAGE),
        (
            "kit/keys.json",
            r#"{"keys":["menu.quit","workspace.manage"]}"#,
        ),
        ("app/info.strings.json", INFO),
        (
            "app/Menu.swift",
            "Text(AppStrings.menuQuit); Text(AppStrings.workspaceManage)\n",
        ),
    ]);
    let project = sandbox.project(APPLE);
    let plan = project.plan().unwrap();
    let paths: Vec<&str> = plan.outputs.iter().map(|o| o.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "app/Localizable.xcstrings",
            "app/AppStringKeys.swift",
            "app/InfoPlist.xcstrings"
        ]
    );
    let keys: Vec<&str> = plan.apple[0]
        .table
        .rows
        .iter()
        .map(|r| r.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "workspace.manage",
            "menu.quit",
            "feature.menu-bar-manager",
            "menuBarManager.title"
        ]
    );
    assert!(plan.outputs[2].text.contains("\"CFBundleDisplayName\" : {"));
    assert!(
        plan.inputs
            .contains(&"packages/menu/package.toml".to_owned())
    );
    // The alias repeats a title (keep: true), so only catalog keys can be unused.
    assert!(unused(&project, &plan).is_empty());
}

#[test]
fn shared_catalog_keys_join_only_as_alias_targets_and_contract_keys_are_used() {
    let sandbox = Sandbox::new(&[
        ("design/strings.json", APPLE_CATALOG),
        (
            "app/own.strings.json",
            INFO.replace(",\"apple\":\"CFBundleDisplayName\"", "")
                .as_str(),
        ),
        ("kit/keys.json", r#"{"keys":["bundle.name"]}"#),
        ("app/Menu.swift", "Text(AppStrings.quit)\n"),
    ]);
    let manifest = r#"
[[apple]]
catalogs = ["app/*.strings.json"]
shared = ["design/strings.json"]
xcstrings = "app/Localizable.xcstrings"
aliases = { "quit" = "menu.quit" }
contracts = ["kit/keys.json"]
sources = ["app/**/*.swift"]
"#;
    let project = sandbox.project(manifest);
    let plan = project.plan().unwrap();
    let keys: Vec<&str> = plan.apple[0]
        .table
        .rows
        .iter()
        .map(|r| r.key.as_str())
        .collect();
    assert_eq!(
        keys,
        ["bundle.name", "quit"],
        "shared keys are not published themselves"
    );
    assert!(plan.inputs.contains(&"design/strings.json".to_owned()));
    assert!(plan.inputs.contains(&"kit/keys.json".to_owned()));
    // `bundle.name` is named by no app source, but the kit contract uses it.
    assert!(
        unused(&project, &plan).is_empty(),
        "{:#?}",
        unused(&project, &plan)
    );
}

#[test]
fn a_missing_contract_key_or_alias_target_fails_planning() {
    let sandbox = Sandbox::new(&[
        ("design/strings.json", APPLE_CATALOG),
        ("packages/menu/package.toml", PACKAGE),
        ("kit/keys.json", r#"{"keys":["theme.system"]}"#),
        ("app/info.strings.json", INFO),
    ]);
    let manifest = APPLE.replace("feature.menu-bar-manager\" }", "feature.gone\" }");
    let errors = sandbox.project(&manifest).plan().unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:#?}");
    assert!(
        errors
            .iter()
            .any(|e| e.contains("alias `menuBarManager.title` names unknown key `feature.gone`"))
    );
    assert!(
        errors
            .iter()
            .any(|e| e.contains("kit contract kit/keys.json needs key `theme.system`"))
    );
}

#[test]
fn audit_finds_cjk_tables_and_fixtures_outside_catalogs_and_stale_allows() {
    let sandbox = Sandbox::new(&[
        ("src/i18n/page.strings.json", PAGE),
        ("src/view.tsx", "const a = 1;\nconst b = '中文';\n"),
        ("src/page-messages.ts", "export const m = {};\n"),
        ("src/sample.fixture.json", "{}\n"),
        ("docs/lesson.md", "# 课程\n"),
        ("img.bin", "\u{0}\u{1}"),
    ]);
    let manifest = format!(
        "{WEB}[[allow]]\npaths = [\"docs/**\"]\nclass = \"content\"\nreason = \"lessons\"\n\
         [[allow]]\npaths = [\"gone/**\"]\nclass = \"baseline\"\nreason = \"old\"\n"
    );
    let project = sandbox.project(&manifest);
    let plan = project.plan().unwrap();
    let found: Vec<String> = audit(&project, &plan)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found.len(), 4, "{found:#?}");
    assert!(found[0].starts_with("i18n.toml: [[allow]] #2 (old) matches no file"));
    assert!(found[1].starts_with("src/page-messages.ts: a hand-written translation table"));
    assert!(found[2].starts_with("src/sample.fixture.json: a fixture or content file"));
    assert!(found[3].starts_with("src/view.tsx:2: CJK text on 1 line(s)"));
}

#[test]
fn the_audit_scope_limits_what_is_read() {
    let sandbox = Sandbox::new(&[("a/x.ts", "'中'\n"), ("b/y.ts", "'中'\n")]);
    let project = sandbox.project("[audit]\ninclude = [\"b/**\"]\n");
    let plan = project.plan().unwrap();
    let found = audit(&project, &plan);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "b/y.ts");
}

#[test]
fn an_output_generated_twice_is_an_error() {
    let sandbox = Sandbox::new(&[("s.json", PAGE)]);
    let single = "[[web.single]]\ncatalog = \"s.json\"\noutput = \"s.ts\"\nprefix = \"s\"\nsummary = \"S\"\n";
    let errors = sandbox
        .project(&format!("[[web]]\n{single}{single}"))
        .plan()
        .unwrap_err();
    assert_eq!(errors, ["s.ts: generated twice"]);
}

#[test]
fn join_resolves_relative_includes() {
    assert_eq!(join("a/b", "../c/d.json").as_deref(), Some("a/c/d.json"));
    assert_eq!(join("a", "./d.json").as_deref(), Some("a/d.json"));
    assert_eq!(join("", "../d.json"), None);
}
