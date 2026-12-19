//! Type declarations, transparent aliases and provenance share actual emitted spans.
use super::super::super::{
    names::GraphName, representation::TypeIr, text::*, tokens::Tokens, type_text,
};
use super::model::*;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::*,
    symbol::*,
    target_resource::{SymbolBindingV1, TargetResourceReadErrorV1 as E},
    validate::*,
};
use std::cell::Cell;
enum Kind<'a> {
    Type(&'a TypeIr<'a>, &'a GraphName),
    Alias(&'a AliasPlan<'a>),
}
fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
fn origin(kind: &Kind<'_>) -> OriginId {
    match kind {
        Kind::Type(ir, _) => ir.origin,
        Kind::Alias(alias) => alias.source.origin,
    }
}
fn local<'a>(kind: &Kind<'a>) -> &'a str {
    match kind {
        Kind::Type(_, name) => &name.local,
        Kind::Alias(alias) => alias.local,
    }
}
pub(in crate::semantic::render::typescript) fn emit<'r>(
    input: &TypeBatchInput<'_>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<TypeBatch, SourceTypeRenderErrorV1> {
    use TypeScriptKeywordV1 as K;
    use TypeScriptPunctuationV1 as P;
    use TypeScriptTokenV1 as T;
    owner.poll()?;
    let request = owner.request();
    let Some(count) = input.types.len().checked_add(input.aliases.len()) else {
        return owner.reject(rejected(E::Limit));
    };
    owner.admit_items(count as u64)?;
    let mut kinds = Vec::new();
    if kinds.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for ir in input.types {
        owner.unit()?;
        let mut selected = None;
        for name in input.names {
            owner.unit()?;
            if name.id == ir.id {
                if selected.is_some() {
                    return owner.reject(rejected(E::DuplicateKey));
                }
                selected = Some(name);
            }
        }
        let Some(name) = selected else {
            return owner.reject(rejected(E::MissingReference));
        };
        // Selected module/file placement must be the exact name-planner result.
        owner.with_wire(
            request,
            |k| {
                if !k.equal(&name.module, input.module)? || !k.equal(&name.artifact, input.path)? {
                    return Err(E::SymbolMismatch);
                }
                Ok(())
            },
            rejected,
        )?;
        kinds.push(Kind::Type(ir, name));
    }
    for alias in input.aliases {
        owner.unit()?;
        if alias.source.visibility != Visibility::Public {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        kinds.push(Kind::Alias(alias));
    }
    let collision = Cell::new(None);
    owner.with_wire(
        request,
        |k| {
            k.path(input.path)?;
            if input.module.is_empty() {
                return Err(E::SymbolMismatch);
            }
            for part in input.module {
                k.ident(part)?;
            }
            for (index, kind) in kinds.iter().enumerate() {
                k.unit()?;
                let key = k.path_key(local(kind))?;
                for imported in [
                    input.ports.root,
                    input.ports.owned,
                    input.ports.token,
                    input.ports.presence,
                    input.ports.scalars.values,
                    input.ports.scalars.standard,
                ] {
                    let imported = k.path_key(imported)?;
                    if k.compare_bytes(&key, &imported)
                        .map_err(|_| E::Limit)?
                        .is_eq()
                    {
                        collision.set(Some((origin(kind), input.glue_origin)));
                        return Err(E::DuplicateKey);
                    }
                }
                for previous in &kinds[..index] {
                    k.unit()?;
                    let other = k.path_key(local(previous))?;
                    if k.compare_bytes(&key, &other).map_err(|_| E::Limit)?.is_eq() {
                        collision.set(Some((origin(kind), origin(previous))));
                        return Err(E::DuplicateKey);
                    }
                }
            }
            Ok(())
        },
        |error| {
            let mut rejection = rejected(error);
            if let Some((origin, other)) = collision.get() {
                rejection.code = RenderRejectCode::NameCollision;
                rejection.issue = ValidationIssue::Name;
                rejection.diagnostics.push(RenderDiagnostic {
                    code: "render.typescript.name_collision".into(),
                    severity: Severity::Error,
                    message: "TypeScript declarations share a transformed name".into(),
                    origin: Some(origin),
                    related: vec![other],
                });
            }
            rejection
        },
    )?;
    let mut glue = Tokens::new();
    glue.syntax("export{};\n", owner)?;
    let glue = glue.finish();
    owner.admit_items(count as u64)?;
    let mut token_lists = Vec::new();
    if token_lists.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for kind in &kinds {
        owner.unit()?;
        token_lists.push(match kind {
            Kind::Type(ir, name) => {
                type_text::declaration_tokens(ir, &name.local, input.names, input.ports, owner)?
            }
            Kind::Alias(alias) => {
                let mut target = None;
                for name in input.names {
                    owner.unit()?;
                    if name.id == alias.source.target {
                        target = Some(name);
                    }
                }
                let Some(target) = target else {
                    return owner.reject(rejected(E::MissingReference));
                };
                let mut tokens = Tokens::new();
                tokens.extend(
                    [
                        T::Keyword(K::Export),
                        T::Punctuation(P::Space),
                        T::Keyword(K::Type),
                        T::Punctuation(P::Space),
                        T::Identifier(alias.local),
                        T::Punctuation(P::Equal),
                        T::Identifier(&target.local),
                        T::Punctuation(P::Semicolon),
                        T::Punctuation(P::Line),
                    ],
                    owner,
                )?;
                tokens.finish()
            }
        });
    }
    let prefix_count = 1 + usize::from(!input.imports.is_empty());
    let Some(length) = count.checked_add(prefix_count) else {
        return owner.reject(rejected(E::Limit));
    };
    owner.admit_items(length as u64)?;
    let mut declarations = Vec::new();
    if declarations.try_reserve_exact(length).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    if !input.imports.is_empty() {
        declarations.push(TypeScriptDeclarationV1 {
            tokens: input.imports,
            origin: input.glue_origin,
        });
    }
    declarations.push(TypeScriptDeclarationV1 {
        tokens: &glue,
        origin: input.glue_origin,
    });
    for (kind, tokens) in kinds.iter().zip(&token_lists) {
        owner.unit()?;
        declarations.push(TypeScriptDeclarationV1 {
            tokens,
            origin: origin(kind),
        });
    }
    let text = emit_typescript_declaration_text_with_work_v1(&declarations, owner)?;
    drop(declarations);
    drop(token_lists);
    drop(glue);
    let content = owner.digest(&text.bytes)?;
    let prefix_end = text.spans[prefix_count - 1].end;
    let output = owner.with_wire(
        request,
        |k| {
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut symbols = Vec::new();
            let mut aliases = Vec::new();
            let mut bindings = Vec::new();
            let mut mappings = Vec::new();
            let mut ids = Vec::new();
            for capacity in [
                input.types.len(),
                input.aliases.len(),
                count,
                count.checked_add(1).ok_or(E::Limit)?,
                count.checked_add(1).ok_or(E::Limit)?,
            ] {
                k.admit_items(capacity as u64).map_err(|_| E::Limit)?;
            }
            symbols
                .try_reserve_exact(input.types.len())
                .map_err(|_| E::Limit)?;
            aliases
                .try_reserve_exact(input.aliases.len())
                .map_err(|_| E::Limit)?;
            bindings.try_reserve_exact(count).map_err(|_| E::Limit)?;
            mappings
                .try_reserve_exact(count.checked_add(1).ok_or(E::Limit)?)
                .map_err(|_| E::Limit)?;
            ids.try_reserve_exact(count.checked_add(1).ok_or(E::Limit)?)
                .map_err(|_| E::Limit)?;
            ids.push(input.glue_origin);
            let mut glue_origins = Vec::new();
            k.admit_items(1).map_err(|_| E::Limit)?;
            glue_origins.try_reserve_exact(1).map_err(|_| E::Limit)?;
            glue_origins.push(input.glue_origin);
            mappings.push(GeneratedMapping {
                artifact: k.copy(input.path)?,
                artifact_content: k.copy(&content)?,
                generated: ByteRange {
                    start: 0,
                    end: prefix_end,
                },
                origins: glue_origins,
                role: MappingRole::GeneratedGlue,
            });
            for (kind, span) in kinds.iter().zip(text.spans.into_iter().skip(prefix_count)) {
                k.unit()?;
                let name = local(kind);
                // Identifier text has already passed the typed text sink. The copy
                // here uses bounded scalar visits and never treats it as a fragment.
                let mut owned = String::new();
                k.admit_items(name.len() as u64).map_err(|_| E::Limit)?;
                owned.try_reserve_exact(name.len()).map_err(|_| E::Limit)?;
                for scalar in name.chars() {
                    for _ in 0..scalar.len_utf8() {
                        k.unit()?;
                    }
                    owned.push(scalar);
                }
                let target = EmittedSymbol {
                    module: k.copy(input.module)?,
                    name: owned,
                    artifact: k.copy(input.path)?,
                };
                match kind {
                    Kind::Type(ir, _) => symbols.push(TypeSymbol {
                        key: SymbolKey {
                            ty: ir.id,
                            role: SymbolRole::Type,
                            member: None,
                        },
                        target: k.copy(&target)?,
                    }),
                    Kind::Alias(alias) => aliases.push(AliasSymbol {
                        symbol: k.copy(&alias.source.symbol)?,
                        target: alias.source.target,
                        emitted: k.copy(&target)?,
                    }),
                }
                let id = origin(kind);
                let mut seen = false;
                for other in &ids {
                    k.unit()?;
                    seen |= *other == id;
                }
                if !seen {
                    ids.push(id);
                }
                let mut mapped_origins = Vec::new();
                k.admit_items(1).map_err(|_| E::Limit)?;
                mapped_origins.try_reserve_exact(1).map_err(|_| E::Limit)?;
                mapped_origins.push(id);
                mappings.push(GeneratedMapping {
                    artifact: k.copy(input.path)?,
                    artifact_content: k.copy(&content)?,
                    generated: ByteRange {
                        start: span.start,
                        end: span.end,
                    },
                    origins: mapped_origins,
                    role: MappingRole::Declaration,
                });
                bindings.push(SymbolBindingV1 {
                    target,
                    declaration_start: span.start,
                    declaration_end: span.end,
                    origin: id,
                    helpers: vec![],
                });
            }
            let mut media_type = String::new();
            k.admit_items(15).map_err(|_| E::Limit)?;
            media_type.try_reserve_exact(15).map_err(|_| E::Limit)?;
            for scalar in "text/typescript".chars() {
                k.unit()?;
                media_type.push(scalar);
            }
            Ok(TypeBatch {
                file: ArtifactFile {
                    path: k.copy(input.path)?,
                    kind: ArtifactKind::Header,
                    bytes: text.bytes,
                    content,
                    media_type,
                    origin_ids: ids,
                },
                symbols,
                aliases,
                bindings,
                mappings,
            })
        },
        rejected,
    )?;
    owner.poll()?;
    Ok(output)
}
