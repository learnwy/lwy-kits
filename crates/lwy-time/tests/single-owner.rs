//! Kit gate: inside lwy-rust, civil-date arithmetic lives only in lwy-time. Another kit crate
//! spelling Hinnant's era constants or the Julian day of the Unix epoch has grown a second copy;
//! it should depend on lwy-time instead. (The products carry the same gate over their own trees.)

use std::path::{Path, PathBuf};

const CONSTANTS: &[&str] = &[
    "719468",
    "719_468",
    "146097",
    "146_097",
    "2440588",
    "2_440_588",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

fn hits(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .filter(|(_, line)| CONSTANTS.iter().any(|constant| line.contains(constant)))
        .map(|(n, _)| n + 1)
        .collect()
}

#[test]
fn civil_date_math_has_one_owner_in_the_kit() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = own.parent().expect("crates directory");
    let mut files = Vec::new();
    rust_files(crates, &mut files);
    let found: Vec<String> = files
        .iter()
        .filter(|path| !path.starts_with(own))
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("read source");
            hits(&text)
                .into_iter()
                .map(move |line| format!("{}:{line}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "civil-date constants outside lwy-time (depend on lwy_time::CivilDate):\n{}",
        found.join("\n")
    );
}

#[test]
fn scan_flags_the_constants() {
    assert_eq!(
        hits("let z = d + 719_468;\n// 146097\nlet e = z / 146097;"),
        [1, 3]
    );
}
