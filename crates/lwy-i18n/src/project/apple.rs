//! Planning the `[[apple]]` outputs: the string catalog, its Swift accessors, the Info.plist
//! catalogs, and the kit key contracts the catalog must satisfy.

use super::{AppleTable, Output, Plan, Project, add_titles, file_name};
use crate::core::manifest::{Apple, InfoPlist, Titles};
use crate::core::table::{Keying, Row, Table};
use crate::render::render_swift::{name_collisions, render_swift};
use crate::render::render_xcstrings::render_xcstrings;
use serde::Deserialize;

/// A kit key contract: the keys a kit looks up, which the product's catalog must define.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    /// The keys.
    pub keys: Vec<String>,
}

/// The suffix every generated accessor file has (the SwiftLint `no_raw_l10n_key` exemption).
pub const SWIFT_SUFFIX: &str = "StringKeys.swift";

pub(super) fn plan(
    project: &Project,
    titles: &[(Titles, Vec<Row>)],
    plan: &mut Plan,
    errors: &mut Vec<String>,
) {
    for apple in &project.manifest.apple {
        let Some(table) = table(project, apple, titles, plan, errors) else {
            continue;
        };
        let mut contract_keys = Vec::new();
        for path in &apple.contracts {
            plan.inputs.push(path.clone());
            match read_contract(project, path) {
                Ok(keys) => {
                    errors.extend(keys.iter().filter(|k| table.get(k).is_none()).map(|k| {
                        format!("{}: kit contract {path} needs key `{k}`", apple.xcstrings)
                    }));
                    contract_keys.extend(keys);
                }
                Err(e) => errors.push(e),
            }
        }
        plan.outputs.push(Output {
            path: apple.xcstrings.clone(),
            from: apple.catalogs.join(", "),
            text: render_xcstrings(&table),
        });
        if let Some(swift) = &apple.swift {
            if !file_name(swift).ends_with(SWIFT_SUFFIX) {
                errors.push(format!(
                    "{swift}: the accessor file name ends in `{SWIFT_SUFFIX}`"
                ));
            }
            errors.extend(name_collisions(table.rows.iter().map(|r| r.key.as_str())));
            plan.outputs.push(Output {
                path: swift.clone(),
                from: apple.xcstrings.clone(),
                text: render_swift(
                    &table,
                    &apple.swift_type,
                    &apple.swift_import,
                    super::MANIFEST,
                ),
            });
        }
        for info in &apple.infoplist {
            infoplist(project, info, plan, errors);
        }
        plan.apple.push(AppleTable {
            path: apple.xcstrings.clone(),
            table,
            sources: apple.sources.clone(),
            contract_keys,
        });
    }
}

/// One `InfoPlist.xcstrings`: its catalogs keyed by their `apple` (Info.plist) keys.
fn infoplist(project: &Project, info: &InfoPlist, plan: &mut Plan, errors: &mut Vec<String>) {
    let mut table: Option<Table> = None;
    read_into(
        project,
        &info.catalogs,
        Keying::Apple,
        &mut table,
        plan,
        errors,
    );
    match table {
        Some(t) => plan.outputs.push(Output {
            path: info.output.clone(),
            from: info.catalogs.join(", "),
            text: render_xcstrings(&t),
        }),
        None => errors.push(format!("{}: no Info.plist catalog matches", info.output)),
    }
}

/// Every catalog matching `globs`, added to `table` (created with the first catalog's languages).
fn read_into(
    project: &Project,
    globs: &[String],
    keying: Keying,
    table: &mut Option<Table>,
    plan: &mut Plan,
    errors: &mut Vec<String>,
) {
    for path in project.select(globs) {
        plan.inputs.push(path.clone());
        match project.catalog(&path) {
            Ok(c) => {
                let t = table.get_or_insert_with(|| Table::new(&c.source, &c.languages));
                if let Err(e) = t.extend(&c, &path, keying) {
                    errors.extend(e);
                }
            }
            Err(e) => errors.extend(e),
        }
    }
}

/// The catalog's rows: its catalogs (keyed by their `apple` keys), titles, then aliases, which
/// may also name a key of a shared catalog.
fn table(
    project: &Project,
    apple: &Apple,
    titles: &[(Titles, Vec<Row>)],
    plan: &mut Plan,
    errors: &mut Vec<String>,
) -> Option<Table> {
    let mut table: Option<Table> = None;
    read_into(
        project,
        &apple.catalogs,
        Keying::Apple,
        &mut table,
        plan,
        errors,
    );
    let mut shared: Option<Table> = None;
    read_into(
        project,
        &apple.shared,
        Keying::Catalog,
        &mut shared,
        plan,
        errors,
    );
    if apple.titles {
        let (config, _) = titles.first().or_else(|| {
            errors.push(format!(
                "{}: `titles = true` but there is no [[titles]]",
                apple.xcstrings
            ));
            None
        })?;
        let t = table.get_or_insert_with(|| Table::new(&config.source, &config.languages));
        add_titles(t, titles, errors);
    }
    let Some(mut table) = table else {
        errors.push(format!("{}: no catalog matches", apple.xcstrings));
        return None;
    };
    for (alias, target) in &apple.aliases {
        let found = table
            .get(target)
            .or_else(|| shared.as_ref().and_then(|s| s.get(target)));
        let Some(row) = found.cloned() else {
            errors.push(format!("alias `{alias}` names unknown key `{target}`"));
            continue;
        };
        let alias_row = Row {
            key: alias.clone(),
            origin: format!("{} alias of `{target}`", super::MANIFEST),
            ..row
        };
        let languages = (table.source.clone(), table.languages.clone());
        if let Err(e) = table.push(alias_row, (&languages.0, &languages.1)) {
            errors.push(e);
        }
    }
    Some(table)
}

/// The keys of a kit contract.
pub fn read_contract(project: &Project, path: &str) -> Result<Vec<String>, String> {
    let text = project.read(path)?;
    serde_json::from_str::<Contract>(&text)
        .map(|c| c.keys)
        .map_err(|e| format!("{path}: {e}"))
}
