//! Planning the `[[apple]]` outputs: the string catalog, its Swift accessors, the Info.plist
//! catalog, and the kit key contracts the catalog must satisfy.

use super::{AppleTable, Output, Plan, Project, add_titles, file_name};
use crate::manifest::{Apple, Titles};
use crate::render_swift::{name_collisions, render_swift};
use crate::render_xcstrings::render_xcstrings;
use crate::table::{Keying, Row, Table};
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
        for contract in &apple.contracts {
            errors.extend(contract_errors(project, contract, &table, &apple.xcstrings));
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
            errors.extend(name_collisions(&table));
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
        if let Some(info) = &apple.infoplist {
            let mut info_table: Option<Table> = None;
            for path in project.select(&info.catalogs) {
                plan.inputs.push(path.clone());
                match project.catalog(&path) {
                    Ok(c) => {
                        let t =
                            info_table.get_or_insert_with(|| Table::new(&c.source, &c.languages));
                        if let Err(e) = t.extend(&c, &path, Keying::Apple) {
                            errors.extend(e);
                        }
                    }
                    Err(e) => errors.extend(e),
                }
            }
            match info_table {
                Some(t) => plan.outputs.push(Output {
                    path: info.output.clone(),
                    from: info.catalogs.join(", "),
                    text: render_xcstrings(&t),
                }),
                None => errors.push(format!("{}: no Info.plist catalog matches", info.output)),
            }
        }
        plan.apple.push(AppleTable {
            path: apple.xcstrings.clone(),
            table,
            sources: apple.sources.clone(),
        });
    }
}

/// The catalog's rows: its catalogs (keyed by their `apple` keys), titles, then aliases.
fn table(
    project: &Project,
    apple: &Apple,
    titles: &[(Titles, Vec<Row>)],
    plan: &mut Plan,
    errors: &mut Vec<String>,
) -> Option<Table> {
    let mut table: Option<Table> = None;
    for path in project.select(&apple.catalogs) {
        plan.inputs.push(path.clone());
        match project.catalog(&path) {
            Ok(c) => {
                let t = table.get_or_insert_with(|| Table::new(&c.source, &c.languages));
                if let Err(e) = t.extend(&c, &path, Keying::Apple) {
                    errors.extend(e);
                }
            }
            Err(e) => errors.extend(e),
        }
    }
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
        let Some(row) = table.get(target).cloned() else {
            errors.push(format!("alias `{alias}` names unknown key `{target}`"));
            continue;
        };
        let alias_row = Row {
            key: alias.clone(),
            origin: format!("{} alias", super::MANIFEST),
            ..row
        };
        let languages = (table.source.clone(), table.languages.clone());
        if let Err(e) = table.push(alias_row, (&languages.0, &languages.1)) {
            errors.push(e);
        }
    }
    Some(table)
}

/// The contract keys `table` does not define.
fn contract_errors(project: &Project, path: &str, table: &Table, output: &str) -> Vec<String> {
    let contract = project.read(path).and_then(|text| {
        serde_json::from_str::<Contract>(&text).map_err(|e| format!("{path}: {e}"))
    });
    match contract {
        Ok(contract) => contract
            .keys
            .iter()
            .filter(|k| table.get(k).is_none())
            .map(|k| format!("{output}: kit contract {path} needs key `{k}`"))
            .collect(),
        Err(e) => vec![e],
    }
}
