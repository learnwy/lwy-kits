//! Planning the `[[web]]` outputs: one dictionary module beside each catalog, and the keyed single
//! modules.

use super::{Output, Plan, Project, WebCatalog, add_titles, dir_of, file_name, join};
use crate::core::catalog::Catalog;
use crate::core::manifest::{Titles, Web};
use crate::core::table::{Keying, Row, Table};
use crate::render::render_single::render_single;
use crate::render::render_ts::{
    Dictionary, Import, WEB_TARGET, export_name, module_specifier, render_dictionary,
};
use std::collections::BTreeMap;

const CATALOG_SUFFIX: &str = ".strings.json";

/// The generated module beside a catalog: `x.strings.json` → `x.strings.ts`.
pub fn dictionary_path(catalog: &str) -> String {
    format!("{}.ts", catalog.strip_suffix(".json").unwrap_or(catalog))
}

pub(super) fn plan(
    project: &Project,
    titles: &[(Titles, Vec<Row>)],
    plan: &mut Plan,
    errors: &mut Vec<String>,
) {
    // Every web catalog of every group, so an include may name a catalog of another group.
    let mut catalogs: BTreeMap<String, (Catalog, usize)> = BTreeMap::new();
    for (group, web) in project.manifest.web.iter().enumerate() {
        for path in project.select(&web.catalogs) {
            if !path.ends_with(CATALOG_SUFFIX) {
                errors.push(format!(
                    "{path}: a web catalog is named `<name>{CATALOG_SUFFIX}`"
                ));
                continue;
            }
            match project.catalog(&path) {
                Ok(c) if !c.languages.iter().any(|l| l == WEB_TARGET) => {
                    errors.push(format!("{path}: a web catalog needs `{WEB_TARGET}` text"));
                }
                Ok(c) => {
                    catalogs.insert(path.clone(), (c, group));
                }
                Err(e) => errors.extend(e),
            }
            plan.inputs.push(path);
        }
    }
    for (path, (catalog, group)) in &catalogs {
        let web = &project.manifest.web[*group];
        match dictionary(path, catalog, web, &catalogs) {
            Ok(text) => plan.outputs.push(Output {
                path: dictionary_path(path),
                from: path.clone(),
                text,
            }),
            Err(e) => errors.extend(e),
        }
        plan.web.push(WebCatalog {
            path: path.clone(),
            catalog: catalog.clone(),
            sources: web.sources.clone(),
        });
    }
    for single in project.manifest.web.iter().flat_map(|w| &w.single) {
        plan.inputs.push(single.catalog.clone());
        let catalog = match project.catalog(&single.catalog) {
            Ok(c) => c,
            Err(e) => {
                errors.extend(e);
                continue;
            }
        };
        let mut table = Table::new(&catalog.source, &catalog.languages);
        if let Err(e) = table.extend(&catalog, &single.catalog, Keying::Catalog) {
            errors.extend(e);
        }
        if single.titles {
            add_titles(&mut table, titles, errors);
        }
        match render_single(&table, single, &single.catalog) {
            Ok(text) => plan.outputs.push(Output {
                path: single.output.clone(),
                from: single.catalog.clone(),
                text,
            }),
            Err(e) => errors.push(format!("{}: {e}", single.output)),
        }
    }
}

/// Render one dictionary after resolving its includes and checking that each source text has
/// one owner in the include closure.
fn dictionary(
    path: &str,
    catalog: &Catalog,
    web: &Web,
    catalogs: &BTreeMap<String, (Catalog, usize)>,
) -> Result<String, Vec<String>> {
    let mut errors = Vec::new();
    let mut includes = Vec::new();
    for inc in &catalog.include {
        match join(dir_of(path), inc).filter(|p| catalogs.contains_key(p)) {
            Some(target) => match module_specifier(dir_of(path), &dictionary_path(&target)) {
                Ok(module) => includes.push(Import {
                    export: export_name(&catalogs[&target].0, file_name(&target)),
                    module,
                }),
                Err(e) => errors.push(format!("{path}: include `{inc}`: {e}")),
            },
            None => errors.push(format!(
                "{path}: include `{inc}` is not a web catalog of this manifest"
            )),
        }
    }
    let mut owners: BTreeMap<&str, String> = BTreeMap::new();
    let mut stack = vec![path.to_owned()];
    let mut seen: Vec<String> = Vec::new();
    while let Some(current) = stack.pop() {
        if seen.contains(&current) {
            if current == path {
                errors.push(format!("{path}: includes itself through its includes"));
            }
            continue;
        }
        seen.push(current.clone());
        let Some((c, _)) = catalogs.get(&current) else {
            continue;
        };
        for entry in &c.entries {
            let english = entry.text(&c.source);
            if let Some(other) = owners.insert(english, format!("{current} `{}`", entry.id)) {
                errors.push(format!(
                    "{path}: source text \"{english}\" is defined by {other} and {current} `{}`; \
                     English is the lookup key, so it has one owner per module",
                    entry.id
                ));
            }
        }
        for inc in &c.include {
            if let Some(target) = join(dir_of(&current), inc) {
                stack.push(target);
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(render_dictionary(&Dictionary {
        catalog,
        file_name: file_name(path),
        export: export_name(catalog, file_name(path)),
        runtime: &web.runtime,
        ids: web.ids,
        includes,
    }))
}
