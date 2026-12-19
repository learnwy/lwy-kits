use super::emission_ir::ordinary_registration::{BODIES, ENTRIES, FACTORY, OrdinaryFactory};
mod operations;
use super::registered_factory;
use crate::semantic::render::rust::{
    names, nominal, origins, package, representation as rep,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

fn file(
    path: &str,
    bytes: Vec<u8>,
    kind: ArtifactKind,
    k: &mut Kernel<'_, '_>,
) -> Result<ArtifactFile, E> {
    k.path(path)?;
    Ok(ArtifactFile {
        path: k.copy(&path.to_owned())?,
        kind,
        content: k.digest(&bytes)?,
        bytes,
        media_type: k.copy(&"text/plain; charset=utf-8".to_owned())?,
        origin_ids: Vec::new(),
    })
}
pub(super) struct Emission {
    pub types: TargetTypesV1,
    pub declarations: Vec<super::emission_ir::Declaration>,
    pub constructions: Vec<super::construction::RustConstructionV1>,
    pub ordinary_factory: OrdinaryFactory,
}

pub(super) fn emit(
    r: &TypeEmissionRequest,
    o: &TargetRenderOptionsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Emission, E> {
    let constructors = registered_factory::plan(r, o.package.symbol_limit, k)?;
    let capacity = r.graph.nodes.len().checked_add(10).ok_or(E::Limit)?;
    if capacity as u64 > u64::from(r.limits.artifact_files) {
        return Err(E::Limit);
    }
    k.admit_items(capacity as u64)?;
    let mut files = Vec::new();
    let mut recorded = Vec::new();
    files.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    files.push(file(
        "Cargo.toml",
        package::bytes(&o.package, k)?,
        ArtifactKind::Manifest,
        k,
    )?);
    files.push(file("src/lib.rs", text::encode(k, |out, k| out.push("mod definitions;\npub(crate) mod constructions;\npub(crate) mod aggregate_constructions;\npub mod values;\npub mod bindings;\npub use values::*;\npub use bindings::Entries;\n", k))?, ArtifactKind::TargetSource, k)?);
    files.push(file(
        "src/definitions.rs",
        text::encode(k, |out, k| nominal::definitions(r, out, k))?,
        ArtifactKind::TargetSource,
        k,
    )?);
    files.push(file(
        "src/values.rs",
        text::encode(k, |out, k| {
            for n in &r.graph.nodes {
                out.push("mod ", k)?;
                out.push(&names::local(n.id, k)?, k)?;
                out.push(";\npub use ", k)?;
                out.push(&names::local(n.id, k)?, k)?;
                out.push("::*;\n", k)?;
            }
            Ok(())
        })?,
        ArtifactKind::TargetSource,
        k,
    )?);
    for n in &r.graph.nodes {
        let path = rep::path(n.id, k)?;
        let (bytes, declarations) = text::encode_recorded(k, |out, k| {
            out.push("use lwy_app_core::{binding::*, execution::{Call, Work}, value::{*, nominal::*}};\nuse crate::values::*;\n", k)?;
            rep::declaration(r, n, out, k)
        })?;
        let mut f = file(&path, bytes, ArtifactKind::TargetSource, k)?;
        k.admit_items(1)?;
        f.origin_ids.try_reserve_exact(1).map_err(|_| E::Limit)?;
        f.origin_ids.push(n.origin);
        for declaration in declarations {
            k.admit_items(1)?;
            recorded.try_reserve(1).map_err(|_| E::Limit)?;
            recorded.push((k.copy(&f.path)?, k.copy(&f.content)?, declaration));
        }
        files.push(f);
    }
    let mut witnesses = Vec::new();
    let (bytes, declarations) = text::encode_recorded(k, |out, k| {
        registered_factory::entries(r, &constructors, &mut witnesses, out, k)
    })?;
    let f = file(ENTRIES, bytes, ArtifactKind::TargetSource, k)?;
    let entries_digest = k.copy(&f.content)?;
    for declaration in declarations {
        k.admit_items(1)?;
        recorded.try_reserve(1).map_err(|_| E::Limit)?;
        recorded.push((k.copy(&f.path)?, k.copy(&f.content)?, declaration));
    }
    files.push(f);
    let mut factory = crate::semantic::request::ByteRange { start: 0, end: 0 };
    let mut registrations = Vec::new();
    let factory_file = file(
        FACTORY,
        text::encode(k, |out, k| {
            registered_factory::factory(
                r,
                &constructors,
                &o.package.package.public_entry,
                &mut factory,
                &mut registrations,
                out,
                k,
            )
        })?,
        ArtifactKind::TargetSource,
        k,
    )?;
    let mut implementations = Vec::new();
    let bodies_file = file(
        BODIES,
        text::encode(k, |out, k| {
            registered_factory::bodies(r, &constructors, &mut implementations, out, k)
        })?,
        ArtifactKind::TargetSource,
        k,
    )?;
    let ordinary_factory = OrdinaryFactory {
        factory,
        factory_digest: k.copy(&factory_file.content)?,
        bodies_digest: k.copy(&bodies_file.content)?,
        entries_digest,
        types: witnesses,
        registrations,
        implementations,
    };
    files.push(factory_file);
    files.push(bodies_file);
    let (bytes, mut constructions) =
        super::construction::emit(r, &constructors, o.package.symbol_limit, k)?;
    files.push(file(
        "src/constructions.rs",
        bytes,
        ArtifactKind::TargetSource,
        k,
    )?);
    let (bytes, mut aggregates) =
        super::construction::aggregate::emit(r, o.package.symbol_limit, k)?;
    files.push(file(
        "src/aggregate_constructions.rs",
        bytes,
        ArtifactKind::TargetSource,
        k,
    )?);
    let (symbols, operations) =
        operations::plan(r, o, &constructors, &constructions, &aggregates, k)?;
    k.admit_items(aggregates.len() as u64)?;
    constructions
        .try_reserve(aggregates.len())
        .map_err(|_| E::Limit)?;
    constructions.append(&mut aggregates);

    let origins = origins::source(r, &mut files, k)?;
    let origin_bytes = k.key(&origins)?;
    files.push(file(
        "origins.json",
        origin_bytes,
        ArtifactKind::OriginMap,
        k,
    )?);
    let mut total = 0u64;
    for f in &files {
        k.unit()?;
        total = total.checked_add(f.bytes.len() as u64).ok_or(E::Limit)?;
    }
    if total > r.limits.artifact_bytes {
        return Err(E::Limit);
    }
    let mut declarations = Vec::new();
    for operation in &operations {
        k.unit()?;
        let mut found = None;
        for (path, artifact, row) in &recorded {
            k.unit()?;
            if row.ty == operation.type_id
                && row.role == operation.role
                && k.equal(&row.member, &operation.member)?
                && k.equal(path, &operation.target.artifact)?
            {
                if found.is_some() {
                    return Err(E::ProjectionMismatch);
                }
                found = Some((artifact, row));
            }
        }
        let mut construction_found = false;
        if found.is_none()
            && matches!(
                operation.role,
                ValueOperationRoleV1::Make | ValueOperationRoleV1::CaseMake
            )
        {
            for frame in &constructions {
                k.unit()?;
                if frame.ty == operation.type_id && k.equal(&frame.finish.0, &operation.target)? {
                    k.admit_items(1)?;
                    declarations.try_reserve(1).map_err(|_| E::Limit)?;
                    declarations.push(super::emission_ir::Declaration {
                        operation: k.copy(operation)?,
                        span: k.copy(&frame.finish.1)?,
                        result: super::emission_ir::RustResultV1::HostCall,
                        context: super::emission_ir::RustContextV1::ConstructionFrame,
                        artifact: k.copy(&frame.artifact)?,
                    });
                    construction_found = true;
                    break;
                }
            }
            if construction_found {
                continue;
            }
        }
        let (artifact, row) = found.ok_or(E::MissingReference)?;
        k.admit_items(1)?;
        declarations.try_reserve(1).map_err(|_| E::Limit)?;
        declarations.push(super::emission_ir::Declaration {
            operation: k.copy(operation)?,
            span: k.copy(&row.span)?,
            result: row.result,
            context: row.context,
            artifact: k.copy(artifact)?,
        });
    }
    Ok(Emission {
        declarations,
        constructions,
        ordinary_factory,
        types: TargetTypesV1 {
            rendered: RenderedTypes {
                files,
                symbols,
                alias_symbols: Vec::new(),
                helper_requirements: Vec::new(),
                origins,
            },
            api: TargetTypeApiV1 {
                schema: k.copy(&"lwy.target-type-api".to_owned())?,
                major: 1,
                minor: 0,
                dialect: Dialect::Rust,
                operations,
                frames: Vec::new(),
                requirements: Vec::new(),
            },
        },
    })
}
