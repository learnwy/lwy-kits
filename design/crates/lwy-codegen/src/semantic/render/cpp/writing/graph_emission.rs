use crate::semantic::render::cpp::{
    graph::{graph_model, graph_operations},
    pipeline::emission_ir::*,
    writing::{emission, graph_bodies, graph_schema, scalar_views, text},
};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};
const HEADER: &str = "include/lwy-generated/types.hpp";
pub(in crate::semantic::render::cpp) struct Plan {
    pub(in crate::semantic::render::cpp) schemas: Vec<graph_model::Schema>,
    pub(in crate::semantic::render::cpp) operations: Vec<graph_operations::Op>,
    pub(in crate::semantic::render::cpp) factory_origin: Option<OriginId>,
}
pub(in crate::semantic::render::cpp) fn plan(
    r: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Plan, E> {
    emission::validate_generated_package(r, &options.package, k)?;
    if options.package.symbol_limit < 17 {
        return Err(E::SymbolMismatch);
    }
    if r.dialect != Dialect::Cpp
        || !r.codecs.is_empty()
        || !options.layouts.is_empty()
        || !options.opaque.is_empty()
    {
        return Err(E::HelperMismatch);
    }
    if r.limits.artifact_files < 6 {
        return Err(E::Limit);
    }
    let schemas = graph_model::schemas(r, k)?;
    for row in &schemas {
        k.admit_items(row.name.len() as u64)?;
        // Include the actual typed-witness member prefix and private code
        // carrier, rather than checking only the public graph TypeSymbol.
        if row
            .name
            .len()
            .checked_add(8)
            .is_none_or(|n| n > options.package.symbol_limit as usize)
        {
            return Err(E::SymbolMismatch);
        }
    }
    for node in &r.graph.nodes {
        if matches!(node.shape, TypeShape::Callable(_)) {
            let at = graph_model::index(&schemas, node.id, k)?;
            if schemas[at].name.len() + 4 > options.package.symbol_limit as usize {
                return Err(E::SymbolMismatch);
            }
        }
    }
    let operations = graph_operations::operations(r, &schemas, k)?;
    for op in &operations {
        if op.api.target.name.len() > options.package.symbol_limit as usize
            || op
                .api
                .target
                .module
                .iter()
                .any(|m| m.len() > options.package.symbol_limit as usize)
        {
            return Err(E::SymbolMismatch);
        }
    }
    Ok(Plan {
        schemas,
        operations,
        factory_origin: r.graph.nodes.first().map(|n| n.origin).or_else(|| {
            r.origins
                .entries
                .iter()
                .find(|o| o.source.is_some())
                .map(|o| o.id)
        }),
    })
}
pub(in crate::semantic::render::cpp) fn emit(
    r: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<GraphEmission, E> {
    let plan = plan(r, options, k)?;
    emit_planned(r, options, &plan, k)
}
pub(in crate::semantic::render::cpp) fn emit_planned(
    r: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    plan: &Plan,
    k: &mut Kernel<'_, '_>,
) -> Result<GraphEmission, E> {
    let app = emission::validate_generated_package(r, &options.package, k)?;
    let schemas = &plan.schemas;
    let operations = &plan.operations;
    let mut declarations = Vec::new();
    k.admit_items(operations.len() as u64)?;
    declarations
        .try_reserve_exact(operations.len())
        .map_err(|_| E::Limit)?;
    let mut readers = Vec::new();
    let mut factories = Vec::new();
    let mut spans = Vec::new();
    k.admit_items(2)?;
    factories.try_reserve_exact(2).map_err(|_| E::Limit)?;
    let bytes = text::encode(k, |out, k| {
        out.push("#pragma once\n#include <lwy/app/std/registered-sequences.hpp>\n#include <lwy/app/source-execution.hpp>\n#include <lwy/app/source-value-ports.hpp>\n#include <lwy/app/source-code-ports.hpp>\n#include <lwy/app/std/collections.hpp>\n#include <lwy/app/std/numeric-values.hpp>\n#include <lwy/app/std/json.hpp>\n#include <lwy-app/text-protocols.h>\n#include <lwy-app/text-work.h>\n#include <limits>\n#if __cplusplus != 202002L\n#error Expected the selected C++20 dialect\n#endif\nnamespace lwy_generated {\n",k)?;
        graph_schema::wrappers(r, schemas, out, k, &mut spans)?;
        for (i, alias) in r.graph.aliases.iter().enumerate() {
            let name = format!("Alias{i}");
            k.ident(&name)?;
            if name.len() > options.package.symbol_limit as usize {
                return Err(E::SymbolMismatch);
            }
            graph_model::index(schemas, alias.target, k)?;
            let start = out.position();
            out.push(&format!("using {name}=T{};\n", alias.target.0), k)?;
            if out.is_writing() {
                super::declaration_spans::push(
                    &mut spans,
                    &["lwy_generated"],
                    &name,
                    alias.origin,
                    start,
                    out.position(),
                    k,
                )?;
            }
        }
        graph_schema::code_types(r, schemas, out, k, &mut spans)?;
        graph_schema::binding(r, schemas, out, k, &mut factories, plan.factory_origin)?;
        for op in operations {
            let start = out.position();
            let (result, port) = graph_bodies::source(op, schemas, out, k)?;
            let end = out.position();
            if out.is_writing() {
                declarations.push(Declaration {
                    operation: k.copy(&op.api)?,
                    port,
                    origin: r.graph.nodes[op.owner].origin,
                    span: ByteRange { start, end },
                    arguments: op.physical,
                    result,
                    artifact: Digest(String::new()),
                    code_type: if op.physical == CppArgumentsV1::Code {
                        Some(EmittedSymbol {
                            module: vec!["lwy_generated".into()],
                            name: format!("Code{}", schemas[op.owner].name),
                            artifact: HEADER.into(),
                        })
                    } else {
                        None
                    },
                });
            }
        }
        scalar_views::emit(r, schemas, out, k, &mut readers)?;
        out.push("};\n}\n", k)
    })?;
    for reader in &readers {
        if reader.target.name.len() > options.package.symbol_limit as usize {
            return Err(E::SymbolMismatch);
        }
    }
    super::declaration_spans::complete(r, &declarations, &readers, &mut spans, k)?;
    let content = k.digest(&bytes)?;
    for declaration in &mut declarations {
        declaration.artifact = k.copy(&content)?;
    }
    let mut files = Vec::new();
    k.admit_items(6)?;
    files.try_reserve_exact(6).map_err(|_| E::Limit)?;
    let mut remaining = r.limits.artifact_bytes;
    let mut origins = k.copy(&r.origins)?;
    files.push(emission::artifact(
        HEADER,
        bytes,
        ArtifactKind::TargetSource,
        None,
        &mut remaining,
        k,
    )?);
    files[0]
        .origin_ids
        .try_reserve_exact(r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for node in &r.graph.nodes {
        k.unit()?;
        files[0].origin_ids.push(node.origin);
    }
    super::declaration_spans::map(&spans, &mut files[0], &mut origins, k)?;
    for factory in &factories {
        if !k.contains(&files[0].origin_ids, &factory.origin)? {
            files[0].origin_ids.try_reserve(1).map_err(|_| E::Limit)?;
            files[0].origin_ids.push(factory.origin);
        }
        k.admit_items(1)?;
        origins.mappings.try_reserve(1).map_err(|_| E::Limit)?;
        origins.mappings.push(GeneratedMapping {
            artifact: HEADER.into(),
            artifact_content: k.copy(&content)?,
            generated: factory.span.clone(),
            origins: vec![factory.origin],
            role: MappingRole::Declaration,
        });
    }
    let source = text::encode(k, |out, k| {
        out.push("#include <lwy-generated/types.hpp>\n", k)
    })?;
    files.push(emission::artifact(
        "src/types.cpp",
        source,
        ArtifactKind::TargetSource,
        None,
        &mut remaining,
        k,
    )?);
    let parts = [
        ("@TYPE@", ""),
        ("@CLONE@", ""),
        ("@APP_SHA@", app),
        ("OR", "||"),
    ];
    for (path, template) in [
        ("CMakeLists.txt", include_str!("CMakeLists.txt.in")),
        (
            "cmake/LwyGeneratedCppConfig.cmake.in",
            include_str!("config.cmake.in"),
        ),
        (
            "cmake/SelectedApp.cmake",
            include_str!("selected-app.cmake.in"),
        ),
    ] {
        let template = template.replace("src/bool.cpp", "src/types.cpp");
        let (bytes, _) = emission::expand(&template, &parts, remaining, k)?;
        files.push(emission::artifact(
            path,
            bytes,
            ArtifactKind::Manifest,
            None,
            &mut remaining,
            k,
        )?);
    }
    let mut api = Vec::new();
    api.try_reserve_exact(operations.len())
        .map_err(|_| E::Limit)?;
    for op in operations {
        k.unit()?;
        api.push(k.copy(&op.api)?);
    }
    let mut symbols = Vec::new();
    symbols
        .try_reserve_exact(r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for node in &r.graph.nodes {
        k.unit()?;
        let name = format!("T{}", node.id.0);
        if name.len() > options.package.symbol_limit as usize {
            return Err(E::SymbolMismatch);
        }
        symbols.push(TypeSymbol {
            key: SymbolKey {
                ty: node.id,
                role: SymbolRole::Type,
                member: None,
            },
            target: EmittedSymbol {
                module: vec!["lwy_generated".into()],
                name,
                artifact: HEADER.into(),
            },
        });
    }
    for reader in &readers {
        k.admit_items(1)?;
        symbols.try_reserve(1).map_err(|_| E::Limit)?;
        symbols.push(TypeSymbol {
            key: SymbolKey {
                ty: reader.ty,
                role: SymbolRole::Accessor,
                member: None,
            },
            target: k.copy(&reader.target)?,
        });
    }
    let mut aliases = Vec::new();
    aliases
        .try_reserve_exact(r.graph.aliases.len())
        .map_err(|_| E::Limit)?;
    // Alias declarations retain identity in metadata and use the same real value
    // carrier. The generated name is independent of an expanded nominal name.
    for (i, alias) in r.graph.aliases.iter().enumerate() {
        k.unit()?;
        let name = format!("Alias{i}");
        aliases.push(AliasSymbol {
            symbol: k.copy(&alias.symbol)?,
            target: alias.target,
            emitted: EmittedSymbol {
                module: vec!["lwy_generated".into()],
                name,
                artifact: HEADER.into(),
            },
        });
    }
    let map = k.key(&origins)?;
    files.push(emission::artifact(
        "origins.json",
        map,
        ArtifactKind::OriginMap,
        None,
        &mut remaining,
        k,
    )?);
    Ok((
        TargetTypesV1 {
            rendered: RenderedTypes {
                files,
                symbols,
                alias_symbols: aliases,
                helper_requirements: vec![],
                origins,
            },
            api: TargetTypeApiV1 {
                schema: "lwy.target-type-api".into(),
                major: 1,
                minor: 0,
                dialect: Dialect::Cpp,
                operations: api,
                frames: vec![],
                requirements: vec![],
            },
        },
        declarations,
        readers,
        factories,
        spans,
    ))
}
