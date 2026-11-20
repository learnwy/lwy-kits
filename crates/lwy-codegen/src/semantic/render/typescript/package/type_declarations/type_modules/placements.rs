//! Type and alias placement retains real source module associations and origins.
use super::super::super::super::{names::GraphName, work::EmissionWork};
use crate::semantic::render::typescript::package::core::{model::*, names};
use crate::semantic::render::typescript::package::type_declarations::aliases::Alias;
use crate::semantic::{
    graph::OriginId, render_control::SourceTypeRenderErrorV1, request::TypeEmissionRequest,
    target_resource::TargetResourceReadErrorV1 as E, target_types::TargetRenderOptionsV1,
};

pub(in crate::semantic::render::typescript::package) struct LocatedAlias<'a> {
    pub alias: &'a Alias<'a>,
    pub path: String,
    pub module: Vec<String>,
}
pub(in crate::semantic::render::typescript::package) struct Group<'a> {
    pub path: &'a String,
    pub module: &'a Vec<String>,
    pub origin: OriginId,
}

pub(in crate::semantic::render::typescript::package) fn aliases<'r, 'a>(
    aliases: &'a [Alias<'a>],
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<LocatedAlias<'a>>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| {
            let mut output = Vec::new();
            k.admit_items(aliases.len() as u64)?;
            output
                .try_reserve_exact(aliases.len())
                .map_err(|_| E::Limit)?;
            for alias in aliases {
                k.unit()?;
                if alias.local.len() > options.package.symbol_limit as usize {
                    return Err(E::Limit);
                }
                let root = k
                    .find(
                        &options.package.module_roots,
                        &alias.source.symbol.module,
                        |root| &root.module,
                    )?
                    .ok_or(E::MissingReference)?;
                let module = k
                    .find(&request.module_names, &root.module, |name| &name.module)?
                    .ok_or(E::MissingReference)?;
                output.push(LocatedAlias {
                    alias,
                    path: names::path(&root.path, k)?,
                    module: k.copy(&module.target)?,
                });
            }
            Ok(output)
        },
        rejected,
    )
}

pub(in crate::semantic::render::typescript::package) fn groups<'r, 'a>(
    graph: &'a [GraphName],
    aliases: &'a [LocatedAlias<'a>],
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<Group<'a>>, SourceTypeRenderErrorV1> {
    let capacity = graph
        .len()
        .checked_add(aliases.len())
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    let mut groups = reserve(capacity, owner)?;
    for name in graph {
        owner.unit()?;
        insert(
            &mut groups,
            Group {
                path: &name.artifact,
                module: &name.module,
                origin: name.origin,
            },
            owner,
        )?;
    }
    for alias in aliases {
        owner.unit()?;
        insert(
            &mut groups,
            Group {
                path: &alias.path,
                module: &alias.module,
                origin: alias.alias.source.origin,
            },
            owner,
        )?;
    }
    Ok(groups)
}

fn insert<'r, 'a>(
    groups: &mut Vec<Group<'a>>,
    group: Group<'a>,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    for existing in groups.iter() {
        owner.unit()?;
        let same = owner.with_wire(
            request,
            |k| {
                let left = k.path_key(existing.path)?;
                let right = k.path_key(group.path)?;
                if !k.compare_bytes(&left, &right)?.is_eq() {
                    return Ok(false);
                }
                if !k.equal(existing.path, group.path)?
                    || !k.equal(existing.module, group.module)?
                {
                    return Err(E::SymbolMismatch);
                }
                Ok(true)
            },
            rejected,
        )?;
        if same {
            return Ok(());
        }
    }
    groups.push(group);
    Ok(())
}
