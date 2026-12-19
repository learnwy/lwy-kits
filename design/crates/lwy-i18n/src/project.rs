//! A repository's i18n project: its manifest, its files, and the outputs they generate. Planning
//! reads and validates every catalog and title source and renders every output in memory;
//! `generate` writes the plan and `check` compares it with the committed files.

mod apple;
mod kit;
mod web;
#[cfg(test)]
mod tests;

use crate::core::catalog::{Catalog, CatalogErrors};
use crate::core::manifest::{Manifest, Titles};
use crate::core::table::{Row, Table};
use crate::core::titles::{extend_with_titles, title_rows};
use crate::glob;
use std::path::{Path, PathBuf};

/// The manifest's file name.
pub const MANIFEST: &str = "i18n.toml";

/// One generated file.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// Path relative to the manifest's directory.
    pub path: String,
    /// What it is generated from, for `--list`.
    pub from: String,
    /// Its full contents.
    pub text: String,
}

/// A web catalog and the sources its unused-key check reads.
#[derive(Clone, Debug)]
pub struct WebCatalog {
    /// Catalog path.
    pub path: String,
    /// The validated catalog.
    pub catalog: Catalog,
    /// Source globs of its group; empty means no unused-key check.
    pub sources: Vec<String>,
}

/// An Apple table and the sources its unused-key check reads.
#[derive(Clone, Debug)]
pub struct AppleTable {
    /// The generated catalog path.
    pub path: String,
    /// Every key it carries.
    pub table: Table,
    /// Swift source globs; empty means no unused-key check.
    pub sources: Vec<String>,
    /// Keys its kit contracts name: a kit uses them, so they are never unused.
    pub contract_keys: Vec<String>,
}

/// A kit's key contract and the sources its unused-key check reads.
#[derive(Clone, Debug)]
pub struct KitContract {
    /// The contract path.
    pub path: String,
    /// Its keys.
    pub keys: Vec<String>,
    /// Swift source globs; empty means no unused-key check.
    pub sources: Vec<String>,
}

/// Everything a project generates and what it read to do so.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// The generated files.
    pub outputs: Vec<Output>,
    /// Every catalog and title source read (the audit skips them: they hold the translations).
    pub inputs: Vec<String>,
    /// Web catalogs, for the unused-key check.
    pub web: Vec<WebCatalog>,
    /// Apple tables, for the unused-key check.
    pub apple: Vec<AppleTable>,
    /// Kit contracts, for the unused-key check.
    pub kits: Vec<KitContract>,
}

/// A manifest with the repository it belongs to.
#[derive(Clone, Debug)]
pub struct Project {
    /// The manifest's directory; every manifest path is relative to it.
    pub root: PathBuf,
    /// The manifest.
    pub manifest: Manifest,
    /// The repository's files under `root` (tracked and untracked, minus ignored), relative to it.
    pub files: Vec<String>,
}

impl Project {
    /// Read the manifest at `manifest_path` with the given file list.
    pub fn load(manifest_path: &Path, files: Vec<String>) -> Result<Project, String> {
        let text = std::fs::read_to_string(manifest_path)
            .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
        let manifest =
            Manifest::parse(&text).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
        let root = manifest_path
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        Ok(Project {
            root,
            manifest,
            files,
        })
    }

    /// Read a file relative to the root.
    pub fn read(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(self.root.join(path)).map_err(|e| format!("{path}: {e}"))
    }

    /// Read and validate a catalog.
    pub fn catalog(&self, path: &str) -> Result<Catalog, Vec<String>> {
        let text = self.read(path).map_err(|e| vec![e])?;
        Catalog::parse(&text).map_err(|CatalogErrors(errors)| {
            errors.iter().map(|e| format!("{path}: {e}")).collect()
        })
    }

    /// The files matching `patterns`.
    pub fn select(&self, patterns: &[String]) -> Vec<String> {
        glob::select(patterns, &self.files)
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    /// Validate every input and render every output.
    pub fn plan(&self) -> Result<Plan, Vec<String>> {
        let mut plan = Plan::default();
        let mut errors = Vec::new();
        let titles = self.titles(&mut plan, &mut errors);
        web::plan(self, &titles, &mut plan, &mut errors);
        apple::plan(self, &titles, &mut plan, &mut errors);
        kit::plan(self, &mut plan, &mut errors);
        plan.inputs.sort();
        plan.inputs.dedup();
        let mut paths: Vec<&str> = plan.outputs.iter().map(|o| o.path.as_str()).collect();
        paths.sort_unstable();
        for pair in paths.windows(2).filter(|w| w[0] == w[1]) {
            errors.push(format!("{}: generated twice", pair[0]));
        }
        if errors.is_empty() {
            Ok(plan)
        } else {
            Err(errors)
        }
    }

    /// Every `[[titles]]` source's rows, with its configuration.
    fn titles(&self, plan: &mut Plan, errors: &mut Vec<String>) -> Vec<(Titles, Vec<Row>)> {
        let mut all = Vec::new();
        for config in &self.manifest.titles {
            let mut rows = Vec::new();
            for path in self.select(&config.sources) {
                match self
                    .read(&path)
                    .map_err(|e| vec![e])
                    .and_then(|text| title_rows(config, &text, &path))
                {
                    Ok(found) => rows.extend(found),
                    Err(e) => errors.extend(e),
                }
                plan.inputs.push(path);
            }
            all.push((config.clone(), rows));
        }
        all
    }
}

/// Append every title row to `table`.
fn add_titles(table: &mut Table, titles: &[(Titles, Vec<Row>)], errors: &mut Vec<String>) {
    for (config, rows) in titles {
        if let Err(e) = extend_with_titles(table, config, rows.clone()) {
            errors.extend(e);
        }
    }
}

/// `dir/rel` with `.` and `..` resolved; `None` when it climbs above the root.
fn join(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            seg => parts.push(seg),
        }
    }
    Some(parts.join("/"))
}

/// The directory part of a relative path (`""` for a file at the root).
fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// The file-name part of a relative path.
fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}
