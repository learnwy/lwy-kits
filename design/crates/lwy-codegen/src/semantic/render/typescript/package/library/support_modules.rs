//! Admitted support bodies use their real carried references, including forward edges.
use super::super::super::{
    names::GraphName, native_types::NativeNamespaces, role_text::TypeName, text::*, tokens::Tokens,
};
use super::support;
use crate::semantic::render::typescript::package::assembly::{collect, imports, json::Json};
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, GeneratedMapping, MappingRole},
    symbol::*,
    target_resource::{
        SourceTargetWorkV1, SupportTypeDefinitionV1, TargetResourceReadErrorV1 as E,
    },
    target_types::TargetRenderOptionsV1,
};

pub(in crate::semantic::render::typescript::package) fn emit(
    options: &TargetRenderOptionsV1,
    graph: &[GraphName],
    definitions: &[SupportTypeDefinitionV1],
    types: &[TypeName<'_>],
    native: &[super::super::super::native_members::NativeMemberPlan<'_>],
    output: &mut TypeDraft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Option<String>, SourceTypeRenderErrorV1> {
    let Some(first) = definitions.first() else {
        return Ok(None);
    };
    let path = Json::text("lwy-support.d.ts", owner)?;
    let namespaces = NativeNamespaces {
        runtime: "LwySupportRuntime",
        values: "LwySupportValues",
        standard: "LwySupportStandard",
    };
    let mut dependencies = reserve(graph.len(), owner)?;
    for name in graph {
        owner.unit()?;
        let Some(stem) = name.artifact.strip_suffix(".ts") else {
            return owner.reject(rejected(E::SymbolMismatch));
        };
        dependencies.push((Json::path("#lwy/", stem, ".js", owner)?, name));
    }
    let mut prefix = Tokens::new();
    prefix.syntax("export {};\n", owner)?;
    for (namespace, entry) in [
        (namespaces.runtime, "@learnwy/app-core/runtime"),
        (namespaces.values, "@learnwy/app-core/values"),
        (namespaces.standard, "@learnwy/app-core/std"),
    ] {
        let package = imports::package(options, entry, owner)?;
        prefix.syntax("import type * as ", owner)?;
        prefix.identifier(namespace, owner)?;
        prefix.syntax(" from ", owner)?;
        prefix.string(&package.public_entry, owner)?;
        prefix.syntax(";\n", owner)?;
    }
    for (module, name) in &dependencies {
        owner.unit()?;
        imports::module_import(&mut prefix, module, &name.local, &name.local, owner)?;
    }
    let prefix = prefix.finish();
    let mut declarations = reserve(definitions.len(), owner)?;
    for definition in definitions {
        owner.unit()?;
        let mut tokens = Tokens::new();
        if !support::native_declaration(&mut tokens, definition, types, &namespaces, native, owner)?
        {
            support::declaration(
                &mut tokens,
                definition,
                types,
                definitions,
                &namespaces,
                owner,
            )?;
        }
        declarations.push(tokens.finish());
    }
    let count = definitions
        .len()
        .checked_add(1)
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    let mut source = reserve(count, owner)?;
    source.push(TypeScriptDeclarationV1 {
        tokens: &prefix,
        origin: first.origin,
    });
    for (tokens, definition) in declarations.iter().zip(definitions) {
        owner.unit()?;
        source.push(TypeScriptDeclarationV1 {
            tokens,
            origin: definition.origin,
        });
    }
    let text = emit_typescript_declaration_text_with_work_v1(&source, owner)?;
    let content = owner.digest(&text.bytes)?;
    let mut mappings = reserve(text.spans.len(), owner)?;
    let mut origins = reserve(definitions.len(), owner)?;
    let request = owner.request();
    for (index, span) in text.spans.iter().enumerate() {
        owner.unit()?;
        mappings.push(owner.with_wire(
            request,
            |k| {
                Ok(GeneratedMapping {
                    artifact: k.copy(&path)?,
                    artifact_content: k.copy(&content)?,
                    generated: ByteRange {
                        start: span.start,
                        end: span.end,
                    },
                    origins: k.copy(&vec![span.origin])?,
                    role: if index == 0 {
                        MappingRole::GeneratedGlue
                    } else {
                        MappingRole::Declaration
                    },
                })
            },
            rejected,
        )?);
        let mut seen = false;
        for origin in &origins {
            owner.unit()?;
            seen |= *origin == span.origin;
        }
        if !seen {
            origins.push(span.origin);
        }
    }
    let file = owner.with_wire(
        request,
        |k| {
            Ok(ArtifactFile {
                path: k.copy(&path)?,
                bytes: text.bytes,
                content,
                kind: ArtifactKind::Header,
                media_type: super::super::super::names::own_text("text/typescript", k)?,
                origin_ids: origins,
            })
        },
        rejected,
    )?;
    collect::type_artifact(output, file, None, owner)?;
    let count = mappings.len();
    collect::append(
        &mut output.write().rendered.origins.mappings,
        mappings,
        count,
        owner,
    )?;
    owner.poll()?;
    Ok(Some(path))
}
