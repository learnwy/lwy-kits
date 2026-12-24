//! Planning the `[[kit]]` outputs: a kit's key contract rendered as its Swift key enum. The
//! contract is the kit's own list of the keys it looks up; every product that uses the kit names
//! the same file under `[[apple]] contracts`, so its catalog must define each key.

use super::apple::read_contract;
use super::{KitContract, Output, Plan, Project, file_name};
use crate::core::text::is_key;
use crate::render::render_swift::{name_collisions, render_kit_keys};

/// The suffix every generated kit key enum file has.
pub const KIT_SUFFIX: &str = "StringKey.swift";

pub(super) fn plan(project: &Project, plan: &mut Plan, errors: &mut Vec<String>) {
    for kit in &project.manifest.kit {
        plan.inputs.push(kit.contract.clone());
        let keys = match read_contract(project, &kit.contract) {
            Ok(keys) => keys,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        if !file_name(&kit.swift).ends_with(KIT_SUFFIX) {
            errors.push(format!(
                "{}: the key enum file name ends in `{KIT_SUFFIX}`",
                kit.swift
            ));
        }
        for (i, key) in keys.iter().enumerate() {
            if !is_key(key) {
                errors.push(format!(
                    "{}: `{key}` does not match the key format",
                    kit.contract
                ));
            }
            if keys[..i].contains(key) {
                errors.push(format!("{}: `{key}` is listed twice", kit.contract));
            }
        }
        errors.extend(
            name_collisions(keys.iter().map(String::as_str))
                .into_iter()
                .map(|e| format!("{}: {e}", kit.contract)),
        );
        plan.outputs.push(Output {
            path: kit.swift.clone(),
            from: kit.contract.clone(),
            text: render_kit_keys(&keys, &kit.swift_type, &kit.contract, super::MANIFEST),
        });
        plan.kits.push(KitContract {
            path: kit.contract.clone(),
            keys,
            sources: kit.sources.clone(),
        });
    }
}

#[cfg(test)]
mod tests;
