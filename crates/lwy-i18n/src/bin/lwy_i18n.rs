//! `lwy-i18n generate|check [--manifest i18n.toml]` and `lwy-i18n --list [--manifest i18n.toml]`.
//!
//! - `generate` validates every catalog and writes each generated file whose bytes differ.
//! - `check` validates, then fails when a generated file is stale, the audit finds UI text or a
//!   translation table outside the catalogs, or a key is unused.
//! - `--list` prints each generated file and what it is generated from.
//!
//! lwy-design sits below the Rust kit (standards ← design ← kits), so this binary cannot use
//! `lwy-output`; [`say`] and [`complain`] are its one writer, as in `lwy-design-gen`.

use lwy_i18n::files::{Written, git_files, write_output};
use lwy_i18n::{MANIFEST, Plan, Project, check};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: lwy-i18n generate [--manifest i18n.toml]\n       \
                     lwy-i18n check [--manifest i18n.toml]\n       \
                     lwy-i18n duplicates [--manifest i18n.toml]\n       \
                     lwy-i18n --list [--manifest i18n.toml]";

/// A result line on stdout. A closed pipe ends output quietly.
fn say(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// A message line on stderr.
fn complain(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verb {
    Generate,
    Check,
    Duplicates,
    List,
}

fn parse_args(args: &[String]) -> Option<(Verb, PathBuf)> {
    let (verb, rest) = args.split_first()?;
    let verb = match verb.as_str() {
        "generate" => Verb::Generate,
        "check" => Verb::Check,
        "duplicates" => Verb::Duplicates,
        "--list" => Verb::List,
        _ => return None,
    };
    match rest {
        [] => Some((verb, PathBuf::from(MANIFEST))),
        [flag, path] if flag == "--manifest" => Some((verb, PathBuf::from(path))),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "-h" || flag == "--help") {
        say(USAGE);
        return ExitCode::SUCCESS;
    }
    let Some((verb, manifest)) = parse_args(&args) else {
        complain(USAGE);
        return ExitCode::from(2);
    };
    match run(verb, &manifest) {
        Ok(code) => code,
        Err(errors) => {
            for e in errors {
                complain(&format!("error: {e}"));
            }
            ExitCode::from(1)
        }
    }
}

fn load(manifest: &Path) -> Result<(Project, Plan), Vec<String>> {
    let root = manifest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let files = git_files(root).map_err(|e| vec![e])?;
    let project = Project::load(manifest, files).map_err(|e| vec![e])?;
    let plan = project.plan()?;
    Ok((project, plan))
}

fn run(verb: Verb, manifest: &Path) -> Result<ExitCode, Vec<String>> {
    let (project, plan) = load(manifest)?;
    match verb {
        Verb::List => {
            for output in &plan.outputs {
                say(&format!("{} <- {}", output.path, output.from));
            }
        }
        Verb::Generate => {
            let mut errors = Vec::new();
            for output in &plan.outputs {
                match write_output(&project, output) {
                    Ok(Written::UpToDate) => say(&format!("up to date: {}", output.path)),
                    Ok(Written::Wrote) => say(&format!("wrote: {}", output.path)),
                    Err(e) => errors.push(e),
                }
            }
            if !errors.is_empty() {
                return Err(errors);
            }
        }
        Verb::Check => {
            let findings = check(&project, &plan);
            if !findings.is_empty() {
                for finding in &findings {
                    complain(&format!("error: {finding}"));
                }
                complain(&format!("lwy-i18n check: {} problem(s)", findings.len()));
                return Ok(ExitCode::from(1));
            }
            say(&format!(
                "lwy-i18n check: {} generated file(s) fresh, audit clean, no unused keys",
                plan.outputs.len()
            ));
        }
        Verb::Duplicates => {
            let findings = lwy_i18n::check::duplicate_values(&plan, 3);
            for finding in &findings {
                say(&finding.to_string());
            }
            say(&format!(
                "lwy-i18n duplicates: {} repeated translation tuple(s) (>= 3 catalogs)",
                findings.len()
            ));
        }
    }
    Ok(ExitCode::SUCCESS)
}
