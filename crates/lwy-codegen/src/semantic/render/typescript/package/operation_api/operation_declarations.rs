//! Ordinary operation declarations retain their actual ABI and measured spans.
mod adoption;
use super::super::super::{
    role_ir,
    role_text::{self, RuntimeNames, TypeName},
    text::*,
    work::EmissionWork,
};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    graph::OriginId,
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, GeneratedMapping, MappingRole},
    symbol::*,
    target_resource::{SymbolBindingV1, TargetResourceReadErrorV1 as E},
    target_types::TypeOperationV1,
};
pub(in crate::semantic::render::typescript::package) use adoption::adopt;

pub(in crate::semantic::render::typescript::package) struct OperationDeclaration<'a> {
    pub operation: &'a TypeOperationV1,
    pub origin: OriginId,
}
pub(in crate::semantic::render::typescript::package) struct OperationDeclarations {
    pub file: ArtifactFile,
    pub bindings: Vec<SymbolBindingV1>,
    pub mappings: Vec<GeneratedMapping>,
}

pub(in crate::semantic::render::typescript::package) fn emit<'r>(
    declarations: &[OperationDeclaration<'_>],
    types: &[TypeName<'_>],
    runtime: &RuntimeNames<'_>,
    imports: &[TypeScriptTokenV1<'_>],
    owner: &mut impl EmissionWork<'r>,
) -> Result<OperationDeclarations, SourceTypeRenderErrorV1> {
    let Some(first) = declarations.first() else {
        return owner.reject(rejected(E::MissingReference));
    };
    let request = owner.request();
    let path = &first.operation.target.artifact;
    owner.with_wire(
        request,
        |k| {
            k.path(path)?;
            if !path.ends_with(".ts") {
                return Err(E::SymbolMismatch);
            }
            for (index, declaration) in declarations.iter().enumerate() {
                k.unit()?;
                let symbol = &declaration.operation.target;
                k.ident(&symbol.name)?;
                if !k.equal(&symbol.artifact, path)?
                    || !k.equal(&symbol.module, &first.operation.target.module)?
                {
                    return Err(E::SymbolMismatch);
                }
                let key = k.path_key(&symbol.name)?;
                for previous in &declarations[..index] {
                    k.unit()?;
                    let previous = k.path_key(&previous.operation.target.name)?;
                    if k.compare_bytes(&key, &previous)?.is_eq() {
                        return Err(E::DuplicateKey);
                    }
                }
            }
            Ok(())
        },
        rejected,
    )?;
    let mut tokens = reserve(declarations.len(), owner)?;
    for declaration in declarations {
        owner.unit()?;
        let role = role_ir::type_operation_ir(&declaration.operation.signature, owner)?;
        tokens.push(role_text::declaration_with_visibility(
            &declaration.operation.target.name,
            &role,
            types,
            &[],
            runtime,
            declaration.operation.visibility,
            owner,
        )?);
    }
    let prefix_tokens = super::super::super::tokens::module_prefix(imports, owner)?;
    let prefix = 1;
    let count = declarations
        .len()
        .checked_add(prefix)
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    let mut source = reserve(count, owner)?;
    source.push(TypeScriptDeclarationV1 {
        tokens: &prefix_tokens,
        origin: first.origin,
    });
    for (tokens, declaration) in tokens.iter().zip(declarations) {
        owner.unit()?;
        source.push(TypeScriptDeclarationV1 {
            tokens,
            origin: declaration.origin,
        });
    }
    let text = emit_typescript_declaration_text_with_work_v1(&source, owner)?;
    let content = owner.digest(&text.bytes)?;
    let mut bindings = reserve(declarations.len(), owner)?;
    let mut mappings = reserve(text.spans.len(), owner)?;
    let mut origins = reserve(declarations.len(), owner)?;
    for (index, span) in text.spans.iter().enumerate() {
        owner.unit()?;
        let mapping = owner.with_wire(
            request,
            |k| {
                Ok(GeneratedMapping {
                    artifact: k.copy(path)?,
                    artifact_content: k.copy(&content)?,
                    generated: ByteRange {
                        start: span.start,
                        end: span.end,
                    },
                    origins: k.copy(&vec![span.origin])?,
                    role: if index < prefix {
                        MappingRole::GeneratedGlue
                    } else {
                        MappingRole::Declaration
                    },
                })
            },
            rejected,
        )?;
        mappings.push(mapping);
        if index >= prefix {
            let declaration = &declarations[index - prefix];
            bindings.push(owner.with_wire(
                request,
                |k| {
                    Ok(SymbolBindingV1 {
                        target: k.copy(&declaration.operation.target)?,
                        declaration_start: span.start,
                        declaration_end: span.end,
                        origin: declaration.origin,
                        helpers: vec![],
                    })
                },
                rejected,
            )?);
            let mut seen = false;
            for origin in &origins {
                owner.unit()?;
                seen |= *origin == declaration.origin;
            }
            if !seen {
                origins.push(declaration.origin);
            }
        }
    }
    let file = owner.with_wire(
        request,
        |k| {
            Ok(ArtifactFile {
                path: k.copy(path)?,
                kind: ArtifactKind::Header,
                bytes: text.bytes,
                content,
                media_type: super::super::super::names::own_text("text/typescript", k)?,
                origin_ids: origins,
            })
        },
        rejected,
    )?;
    owner.poll()?;
    Ok(OperationDeclarations {
        file,
        bindings,
        mappings,
    })
}

#[cfg(test)]
mod tests;
