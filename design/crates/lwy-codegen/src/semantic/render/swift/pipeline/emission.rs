//! Actual Swift declarations, ordinary operations and exact UTF-8 symbol spans.
use super::{
    names, package,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{wire::closed_wire::Kernel, *},
    target_types::*,
};
use TargetResourceReadErrorV1 as E;
mod declarations;
mod origins;
use declarations::{Key, source};

pub(in crate::semantic::render::swift) struct Emission {
    pub(in crate::semantic::render::swift) types: TargetTypesV1,
    pub(in crate::semantic::render::swift) spans: Vec<SymbolBindingV1>,
}

struct Node<'a> {
    node: &'a TypeNode,
    name: String,
    clone: String,
    release: String,
    equal: Option<String>,
}

pub(in crate::semantic::render::swift) fn emit(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    support: &[SupportTypeDefinitionV1],
    range: &[crate::semantic::range_protocol::RangeProtocolBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<Emission, E> {
    let limit = options.package.symbol_limit;
    let count = request.graph.nodes.len();
    k.admit_items(count as u64)?;
    let mut nodes = Vec::new();
    nodes.try_reserve_exact(count).map_err(|_| E::Limit)?;
    for node in &request.graph.nodes {
        k.unit()?;
        let mut equal = false;
        for derive in &node.derives {
            k.unit()?;
            equal |= derive.protocol == "Eq";
        }
        nodes.push(Node {
            node,
            name: names::type_name(node.id, limit, k)?,
            clone: names::operation(node.id, "clone", limit, k)?,
            release: names::operation(node.id, "release", limit, k)?,
            equal: if equal {
                Some(names::operation(node.id, "equal", limit, k)?)
            } else {
                None
            },
        });
    }
    let root = package::root(&options.package, k)?;
    let source_path = join(&root, "Types.swift", k)?;
    let module = &options.package.package.public_entry;
    let mut aliases = Vec::new();
    k.admit_items(request.graph.aliases.len() as u64)?;
    aliases
        .try_reserve_exact(request.graph.aliases.len())
        .map_err(|_| E::Limit)?;
    for alias in &request.graph.aliases {
        k.unit()?;
        aliases.push((alias, names::alias(&alias.symbol, limit, k)?));
    }
    let member_entries = super::member_api::plan(request, support, module, &source_path, limit, k)?;
    let codec_recipes = super::codec::prepare(request, range, limit, k)?;
    let capacity = count
        .checked_mul(4)
        .and_then(|n| n.checked_add(aliases.len()))
        .and_then(|n| n.checked_add(member_entries.len()))
        .ok_or(E::Limit)?;
    k.admit_items(capacity as u64)?;
    let mut spans = Vec::new();
    spans.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    let mut symbols = Vec::new();
    symbols
        .try_reserve_exact(
            count
                .checked_mul(3)
                .and_then(|n| n.checked_add(member_entries.len()))
                .ok_or(E::Limit)?,
        )
        .map_err(|_| E::Limit)?;
    let mut operations = Vec::new();
    operations
        .try_reserve_exact(
            count
                .checked_mul(3)
                .and_then(|n| n.checked_add(member_entries.len()))
                .ok_or(E::Limit)?,
        )
        .map_err(|_| E::Limit)?;
    let mut alias_symbols = Vec::new();
    alias_symbols
        .try_reserve_exact(aliases.len())
        .map_err(|_| E::Limit)?;
    let mut unit = None;
    let mut boolean = None;
    for node in &request.graph.nodes {
        k.unit()?;
        match node.shape {
            TypeShape::Scalar(ScalarKind::Unit) => unit = Some(TargetTypeRefV1::Graph(node.id)),
            TypeShape::Scalar(ScalarKind::Bool) => boolean = Some(TargetTypeRefV1::Graph(node.id)),
            _ => {}
        }
    }
    if unit.is_none() {
        unit = super::support::scalar_reference(ScalarKind::Unit, support, k)?;
    }
    if boolean.is_none() {
        boolean = super::support::scalar_reference(ScalarKind::Bool, support, k)?;
    }
    let mut sizing = Text::sizing();
    source(
        request,
        &nodes,
        &aliases,
        unit.as_ref(),
        boolean.as_ref(),
        support,
        &member_entries,
        &codec_recipes,
        &mut sizing,
        k,
        |_, _, _, _, _, _| Ok(()),
    )?;
    let mut writing = Text::writing(sizing.position(), k)?;
    let mut fragments = Vec::new();
    source(
        request,
        &nodes,
        &aliases,
        unit.as_ref(),
        boolean.as_ref(),
        support,
        &member_entries,
        &codec_recipes,
        &mut writing,
        k,
        |key, role, origin, start, end, k| {
            if let Key::Mapping(mapping_role) = key {
                k.admit_items(1)?;
                fragments.try_reserve(1).map_err(|_| E::Limit)?;
                fragments.push((origin, start, end, mapping_role));
                return Ok(());
            }
            let return_ownership = if matches!(&key, Key::Clone(node) if !matches!(lease(node.node), Lease::Inline))
            {
                ReturnOwnership::Owned
            } else {
                ReturnOwnership::Value
            };
            let (id, name, member) = match key {
                Key::Type(node) => (node.node.id, &node.name, None),
                Key::Clone(node) => (node.node.id, &node.clone, None),
                Key::Release(node) => (node.node.id, &node.release, None),
                Key::Equal(node) => (
                    node.node.id,
                    node.equal.as_ref().ok_or(E::SymbolMismatch)?,
                    None,
                ),
                Key::Alias(alias, name) => (alias.target, name, Some(alias)),
                Key::Member(entry) => (entry.operation.type_id, &entry.operation.target.name, None),
                Key::Mapping(_) => return Err(E::ProjectionMismatch),
            };
            spans.push(SymbolBindingV1 {
                target: EmittedSymbol {
                    module: vec![k.copy(module)?],
                    name: k.copy(name)?,
                    artifact: k.copy(&source_path)?,
                },
                declaration_start: start,
                declaration_end: end,
                origin,
                helpers: vec![],
            });
            let target = k.copy(&spans.last().ok_or(E::SymbolMismatch)?.target)?;
            if let Key::Member(entry) = key {
                operations.push(k.copy(&entry.operation)?);
                if entry.operation.role == ValueOperationRoleV1::Project
                    && !matches!(
                        k.find(&request.graph.nodes, &id, |node| &node.id)?
                            .ok_or(E::MissingReference)?
                            .shape,
                        TypeShape::Union { .. }
                    )
                {
                    symbols.push(TypeSymbol {
                        key: SymbolKey {
                            ty: id,
                            role: SymbolRole::Accessor,
                            member: k.copy(&entry.operation.member)?,
                        },
                        target,
                    });
                }
                return Ok(());
            }
            if let Some(alias) = member {
                alias_symbols.push(AliasSymbol {
                    symbol: k.copy(&alias.symbol)?,
                    target: id,
                    emitted: target,
                });
            } else if let Some(role) = role {
                let returns = if role == ValueOperationRoleV1::Release {
                    k.copy(unit.as_ref().ok_or(E::MissingReference)?)?
                } else if role == ValueOperationRoleV1::Equal {
                    k.copy(boolean.as_ref().ok_or(E::MissingReference)?)?
                } else {
                    TargetTypeRefV1::Graph(id)
                };
                let ownership = if role == ValueOperationRoleV1::Release {
                    Ownership::Own
                } else {
                    Ownership::Value
                };
                let parameters = if role == ValueOperationRoleV1::Equal {
                    vec![id, id]
                } else {
                    vec![id]
                };
                operations.push(TypeOperationV1 {
                    type_id: id,
                    role,
                    member: None,
                    target: k.copy(&target)?,
                    signature: ConcreteTargetSignatureV1 {
                        context: TargetContextV1::None,
                        parameters: parameters
                            .iter()
                            .map(|id| TargetParameterV1 {
                                r#type: TargetTypeRefV1::Graph(*id),
                                ownership,
                            })
                            .collect(),
                        returns,
                        return_ownership,
                        convention: TargetConventionV1::Leaf,
                    },
                    visibility: TargetVisibilityV1::Public,
                    ownership: parameters.iter().map(|_| ownership).collect(),
                    return_ownership,
                });
                if role != ValueOperationRoleV1::Equal {
                    symbols.push(TypeSymbol {
                        key: SymbolKey {
                            ty: id,
                            role: if role == ValueOperationRoleV1::Clone {
                                SymbolRole::Clone
                            } else {
                                SymbolRole::Release
                            },
                            member: None,
                        },
                        target,
                    });
                }
            } else {
                symbols.push(TypeSymbol {
                    key: SymbolKey {
                        ty: id,
                        role: SymbolRole::Type,
                        member: None,
                    },
                    target,
                });
            }
            Ok(())
        },
    )?;
    let bytes = writing.finish(k)?;
    // Every indexed symbol has this same artifact/module; name order is its exact shared resource order.
    k.sort(&mut spans, |span| &span.target.name)?;
    let content = k.digest(&bytes)?;
    let (origins, origin_ids) =
        origins::source(request, &source_path, &content, &spans, fragments, k)?;
    let manifest = package::source(&options.package, k)?;
    let manifest_content = k.digest(&manifest)?;
    if bytes.len().checked_add(manifest.len()).ok_or(E::Limit)? as u64
        > request.limits.artifact_bytes
        || request.limits.artifact_files < 2
    {
        return Err(E::Limit);
    }
    Ok(Emission {
        types: TargetTypesV1 {
            rendered: RenderedTypes {
                files: vec![
                    ArtifactFile {
                        path: source_path,
                        kind: ArtifactKind::TargetSource,
                        bytes,
                        content,
                        media_type: "text/x-swift; charset=utf-8".into(),
                        origin_ids,
                    },
                    ArtifactFile {
                        path: "Package.swift".into(),
                        kind: ArtifactKind::Manifest,
                        bytes: manifest,
                        content: manifest_content,
                        media_type: "text/x-swift; charset=utf-8".into(),
                        origin_ids: vec![],
                    },
                ],
                symbols,
                alias_symbols,
                helper_requirements: vec![],
                origins,
            },
            api: TargetTypeApiV1 {
                schema: "lwy.target-type-api".into(),
                major: 1,
                minor: 0,
                dialect: Dialect::Swift,
                operations,
                frames: vec![],
                requirements: vec![],
            },
        },
        spans,
    })
}

enum Lease {
    Inline,
    Result,
    Throwing,
}
fn lease(node: &TypeNode) -> Lease {
    match node.shape {
        TypeShape::Scalar(
            ScalarKind::String | ScalarKind::Bytes | ScalarKind::BigInt | ScalarKind::Decimal,
        ) => Lease::Result,
        TypeShape::Scalar(ScalarKind::Json | ScalarKind::Regex) => Lease::Throwing,
        TypeShape::Range(_) | TypeShape::Scalar(_) | TypeShape::Callable(_) => Lease::Inline,
        TypeShape::Tuple(ref fields) if fields.is_empty() => Lease::Inline,
        _ => Lease::Throwing,
    }
}

fn join(root: &str, suffix: &str, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    text::string(k, |out, k| {
        out.push(root, k)?;
        out.push("/", k)?;
        out.push(suffix, k)
    })
}
