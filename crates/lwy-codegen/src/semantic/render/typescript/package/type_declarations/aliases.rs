//! Transparent source aliases keep their own identity and actual declaration spans.
use super::super::super::{
    family_source::FamilyInput, names, native_types::*, text::*, tokens::Tokens,
};
use crate::semantic::render::typescript::package::assembly::collect;
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, SymbolBindingV1, TargetResourceReadErrorV1 as E},
};

pub(in crate::semantic::render::typescript::package) struct Alias<'a> {
    pub(in crate::semantic::render::typescript::package) source: &'a TypeAlias,
    pub(in crate::semantic::render::typescript::package) local: String,
    label: u32,
}
pub(in crate::semantic::render::typescript::package) fn plan<'r, 'a>(
    request: &'a TypeEmissionRequest,
    first_label: usize,
    owner: &mut impl super::super::super::work::EmissionWork<'r>,
) -> Result<Vec<Alias<'a>>, SourceTypeRenderErrorV1> {
    owner.with_wire(
        request,
        |k| {
            let order = k.order(&request.graph.aliases, |alias| &alias.symbol)?;
            let mut aliases = Vec::new();
            k.admit_items(order.len() as u64).map_err(|_| E::Limit)?;
            aliases
                .try_reserve_exact(order.len())
                .map_err(|_| E::Limit)?;
            for (rank, index) in order.into_iter().enumerate() {
                k.unit()?;
                let source = &request.graph.aliases[index];
                if source.visibility != Visibility::Public {
                    continue;
                }
                aliases.push(Alias {
                    source,
                    local: names::indexed("LAlias_S", rank, k)?,
                    label: u32::try_from(first_label.checked_add(rank).ok_or(E::Limit)?)
                        .map_err(|_| E::Limit)?,
                });
            }
            Ok(aliases)
        },
        rejected,
    )
}
pub(in crate::semantic::render::typescript::package) fn source<'a>(
    aliases: &'a [Alias<'a>],
    input: &FamilyInput<'a>,
    tokens: &mut Tokens<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for alias in aliases {
        owner.unit()?;
        for ty in input.types {
            if owner
                .compare_bytes(ty.name.as_bytes(), alias.local.as_bytes())?
                .is_eq()
            {
                return owner.reject(rejected(E::SymbolMismatch));
            }
        }
        tokens.push(
            TypeScriptTokenV1::SpanStart {
                label: alias.label,
                origin: alias.source.origin,
            },
            owner,
        )?;
        tokens.syntax("export type ", owner)?;
        tokens.identifier(&alias.local, owner)?;
        tokens.syntax("=", owner)?;
        child(tokens, alias.source.target, input.types, owner)?;
        tokens.syntax(";\n", owner)?;
        tokens.push(TypeScriptTokenV1::SpanEnd(alias.label), owner)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript::package) fn collect(
    aliases: &[Alias<'_>],
    path: &String,
    digest: &Digest,
    spans: &[TypeScriptMarkedSpanV1],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    for alias in aliases {
        owner.unit()?;
        let (symbol, binding, mapping) = owner.with_wire(
            request,
            |k| {
                let mut selected = None;
                for span in spans {
                    k.unit()?;
                    if span.label == alias.label {
                        selected = Some(&span.span);
                    }
                }
                let span = selected.ok_or(E::SymbolMismatch)?;
                let target = EmittedSymbol {
                    module: vec![names::own_text("lwyTypes", k)?],
                    name: k.copy(&alias.local)?,
                    artifact: k.copy(path)?,
                };
                Ok((
                    AliasSymbol {
                        symbol: k.copy(&alias.source.symbol)?,
                        target: alias.source.target,
                        emitted: k.copy(&target)?,
                    },
                    SymbolBindingV1 {
                        target,
                        declaration_start: span.start,
                        declaration_end: span.end,
                        origin: alias.source.origin,
                        helpers: vec![],
                    },
                    GeneratedMapping {
                        artifact: k.copy(path)?,
                        artifact_content: k.copy(digest)?,
                        generated: ByteRange {
                            start: span.start,
                            end: span.end,
                        },
                        origins: vec![alias.source.origin],
                        role: MappingRole::Declaration,
                    },
                ))
            },
            rejected,
        )?;
        let (types, projection) = draft.parts();
        collect::append(&mut types.rendered.alias_symbols, [symbol], 1, owner)?;
        collect::append(&mut types.rendered.origins.mappings, [mapping], 1, owner)?;
        collect::append(&mut projection.symbol_bindings, [binding], 1, owner)?;
    }
    Ok(())
}
pub(in crate::semantic::render::typescript::package) fn origins(
    aliases: &[Alias<'_>],
    origins: &mut Vec<OriginId>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for alias in aliases {
        owner.unit()?;
        let mut seen = false;
        for origin in origins.iter() {
            owner.unit()?;
            seen |= *origin == alias.source.origin;
        }
        if !seen {
            collect::append(origins, [alias.source.origin], 1, owner)?;
        }
    }
    Ok(())
}
