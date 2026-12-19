//! Assemble actual Kotlin source artifacts and their declaration evidence.
use super::ranges;
use super::structure;
use super::{Emission, EmissionOptions, debug, wrappers};
use crate::semantic::render::kotlin::{package, shape, text};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(super) fn assemble(
    request: &TypeEmissionRequest,
    plan: &TargetPackagePlanV1,
    bindings: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    private_count: usize,
    scalars: ranges::range::Scalars,
    input: EmissionOptions<'_, '_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Emission, E> {
    let EmissionOptions {
        debug,
        requirements,
        record_ir,
        factory,
    } = input;
    let count = (request.graph.nodes.len() - private_count)
        .checked_add(4)
        .ok_or(E::Limit)?;
    if count as u64 > u64::from(request.limits.artifact_files) {
        return Err(E::Limit);
    }
    k.admit_items(count as u64)?;
    let mut files = Vec::new();
    files.try_reserve_exact(count).map_err(|_| E::Limit)?;
    let mut origins = k.copy(&request.origins)?;
    let mut index = ranges::index::Index::new();
    let mut declarations = Vec::new();
    let mut owners = Vec::new();
    let mut callables = Vec::new();
    let mut remaining = request.limits.artifact_bytes;
    for (path, bytes) in [
        ("settings.gradle.kts", package::settings(plan, k)?),
        (
            "build.gradle.kts",
            if let Some(factory) = factory {
                package::build_factory(plan, factory, k)?
            } else {
                package::build(plan, k)?
            },
        ),
        (
            "gradle.properties",
            text::encode(k, |out, k| {
                out.push(include_str!("../gradle.properties.in"), k)
            })?,
        ),
    ] {
        files.push(file(
            path,
            bytes,
            ArtifactKind::Manifest,
            &[],
            &mut remaining,
            k,
        )?);
    }
    for node in &request.graph.nodes {
        k.unit()?;
        if ranges::range::private_wire(request, bindings, node, k)? {
            continue;
        }
        let module_suffix = debug.and_then(|support| support.module_suffix(node.id));
        let path = text::string(k, |out, k| {
            out.push(package::SOURCE_ROOT, k)?;
            out.push("/", k)?;
            out.push(&plan.package.public_entry, k)?;
            out.push("/", k)?;
            if let Some(module) = module_suffix {
                out.push(module, k)?;
                out.push("/", k)?;
            }
            shape::ty(out, node.id, k)?;
            out.push(".kt", k)
        })?;
        let lookup_type = match node.shape {
            TypeShape::Map { value, .. } => shape::option_for(&request.graph.nodes, value, k)?,
            _ => None,
        };
        let mut nominal = if factory.is_some() && wrappers::nominal::supports(&node.shape) {
            Some(wrappers::nominal::generate(
                request,
                node,
                plan,
                &path,
                scalars.unit.ok_or(E::MissingReference)?,
                k,
            )?)
        } else {
            None
        };
        let mut callable_record = None;
        let mut callable_entry = None;
        let mut structural_operations = Vec::new();
        let (operations, (bytes, spans)) = if let Some(nominal) = &mut nominal {
            (
                [None; 6],
                (
                    std::mem::take(&mut nominal.bytes),
                    std::array::from_fn(|_| None),
                ),
            )
        } else if factory.is_some() && structure::callable::supports(node) {
            let (bytes, spans, declaration, entry) =
                structure::callable::generate(node, &path, plan, k)?;
            callable_record = Some(declaration);
            callable_entry = Some(entry);
            ([None; 6], (bytes, spans))
        } else if factory.is_some() && structure::composite::supports(&node.shape) {
            let (bytes, spans, cases) =
                structure::composite::generate(request, node, plan, &path, k)?;
            structural_operations = cases;
            ([None; 6], (bytes, spans))
        } else if let TypeShape::Range(integer) = node.shape {
            let operations = ranges::range::operations(node, integer, scalars, debug, k)?;
            let factory = if factory.is_some() {
                Some((path.as_str(), scalars.unit.ok_or(E::MissingReference)?))
            } else {
                None
            };
            let (bytes, spans, records) =
                ranges::range::generate(request, node.id, integer, plan, &operations, factory, k)?;
            structural_operations = records;
            (operations, (bytes, spans))
        } else if let Some(support) = debug.filter(|_| module_suffix.is_some()) {
            debug::generate(node.id, plan, support, k)?
        } else {
            let debug_result = debug.is_some_and(|support| support.result == node.id);
            let operations = if debug_result {
                [None; 6]
            } else {
                ranges::family::operations(node, scalars.index, scalars.boolean, lookup_type)
            };
            let nested = ranges::nested_range::plan(request, node, bindings, k)?;
            let source = structure::source::generate(
                request,
                node,
                plan,
                &operations,
                nested,
                debug_result,
                k,
            )?;
            (operations, source)
        };
        let file = file(
            &path,
            bytes,
            ArtifactKind::TargetSource,
            &[node.origin],
            &mut remaining,
            k,
        )?;
        for span in spans.iter().flatten() {
            k.admit_items(2)?;
            origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
            origins.mappings.push(GeneratedMapping {
                artifact: k.copy(&file.path)?,
                artifact_content: k.copy(&file.content)?,
                generated: k.copy(span)?,
                origins: k.copy(&file.origin_ids)?,
                role: MappingRole::Declaration,
            });
        }
        let operation_start = index.operations.len();
        if let Some(declaration) = callable_record {
            k.admit_items(1)?;
            callables.try_reserve(1).map_err(|_| E::Limit)?;
            callables.push(declaration);
        }
        if let Some(nominal) = nominal {
            let count = nominal
                .symbols
                .len()
                .checked_add(nominal.operations.len())
                .and_then(|n| n.checked_add(nominal.declarations.len()))
                .ok_or(E::Limit)?;
            k.admit_items(count as u64)?;
            index
                .symbols
                .try_reserve(nominal.symbols.len())
                .map_err(|_| E::Limit)?;
            index
                .operations
                .try_reserve(nominal.operations.len())
                .map_err(|_| E::Limit)?;
            declarations
                .try_reserve(nominal.declarations.len())
                .map_err(|_| E::Limit)?;
            index.symbols.extend(nominal.symbols);
            index.operations.extend(nominal.operations);
            declarations.extend(nominal.declarations);
            k.admit_items(1)?;
            owners.try_reserve(1).map_err(|_| E::Limit)?;
            owners.push(nominal.owner);
            k.admit_items(1)?;
            origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
            origins.mappings.push(GeneratedMapping {
                artifact: k.copy(&file.path)?,
                artifact_content: k.copy(&file.content)?,
                generated: ByteRange {
                    start: 0,
                    end: file.bytes.len() as u64,
                },
                origins: k.copy(&file.origin_ids)?,
                role: MappingRole::Declaration,
            });
            files.push(file);
            continue;
        }
        index.record(
            node,
            &request.graph.nodes,
            scalars.unit,
            &operations,
            ranges::index::Location {
                path: &file.path,
                module_suffix,
                plan,
            },
            k,
        )?;
        if record_ir {
            ranges::ir::record(
                &mut declarations,
                &index.operations[operation_start..],
                &operations,
                &spans,
                &file,
                k,
            )?;
        }
        if let Some(entry) = callable_entry {
            k.admit_items(2)?;
            index.operations.try_reserve(1).map_err(|_| E::Limit)?;
            declarations.try_reserve(1).map_err(|_| E::Limit)?;
            index.operations.push(k.copy(&entry.operation)?);
            declarations.push(entry);
        }
        for case in structural_operations {
            let symbol = match case.operation.role {
                ValueOperationRoleV1::Make => Some(SymbolRole::Constructor),
                ValueOperationRoleV1::Clone => Some(SymbolRole::Clone),
                ValueOperationRoleV1::Release => Some(SymbolRole::Release),
                _ => None,
            };
            if let Some(role) = symbol {
                k.admit_items(1)?;
                index.symbols.try_reserve(1).map_err(|_| E::Limit)?;
                index.symbols.push(TypeSymbol {
                    key: SymbolKey {
                        ty: node.id,
                        role,
                        member: None,
                    },
                    target: k.copy(&case.operation.target)?,
                });
            }
            k.admit_items(3)?;
            index.operations.try_reserve(1).map_err(|_| E::Limit)?;
            declarations.try_reserve(1).map_err(|_| E::Limit)?;
            origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
            origins.mappings.push(GeneratedMapping {
                artifact: k.copy(&file.path)?,
                artifact_content: k.copy(&file.content)?,
                generated: k.copy(&case.span)?,
                origins: k.copy(&file.origin_ids)?,
                role: MappingRole::Declaration,
            });
            index.operations.push(k.copy(&case.operation)?);
            declarations.push(case);
        }
        files.push(file);
    }
    let bytes = k.key(&origins)?;
    files.push(file(
        "origins.json",
        bytes,
        ArtifactKind::OriginMap,
        &[],
        &mut remaining,
        k,
    )?);
    k.admit_items(requirements.len() as u64)?;
    let mut helper_requirements = Vec::new();
    helper_requirements
        .try_reserve_exact(requirements.len())
        .map_err(|_| E::Limit)?;
    for requirement in requirements {
        helper_requirements.push(k.copy(requirement)?);
    }
    let api_requirements = k.copy(&helper_requirements)?;
    let types = TargetTypesV1 {
        rendered: RenderedTypes {
            files,
            symbols: index.symbols,
            alias_symbols: Vec::new(),
            helper_requirements,
            origins,
        },
        api: TargetTypeApiV1 {
            schema: k.copy(&"lwy.target-type-api".to_owned())?,
            major: 1,
            minor: 0,
            dialect: Dialect::Kotlin {
                route: KotlinRoute::Jvm,
                jvm_target: Some(17),
            },
            operations: index.operations,
            frames: Vec::new(),
            requirements: api_requirements,
        },
    };
    Ok(Emission {
        package: k.copy(&plan.package)?,
        types,
        declarations,
        owners,
        callables,
    })
}

fn file(
    path: &str,
    bytes: Vec<u8>,
    kind: ArtifactKind,
    origins: &[OriginId],
    remaining: &mut u64,
    k: &mut Kernel<'_, '_>,
) -> Result<ArtifactFile, E> {
    *remaining = remaining.checked_sub(bytes.len() as u64).ok_or(E::Limit)?;
    k.path(path)?;
    k.admit_items(origins.len() as u64)?;
    let mut origin_ids = Vec::new();
    origin_ids
        .try_reserve_exact(origins.len())
        .map_err(|_| E::Limit)?;
    origin_ids.extend_from_slice(origins);
    Ok(ArtifactFile {
        path: text::string(k, |out, k| out.push(path, k))?,
        content: k.digest(&bytes)?,
        bytes,
        kind,
        media_type: k.copy(
            &match kind {
                ArtifactKind::OriginMap => "application/json",
                _ => "text/plain; charset=utf-8",
            }
            .to_owned(),
        )?,
        origin_ids,
    })
}
