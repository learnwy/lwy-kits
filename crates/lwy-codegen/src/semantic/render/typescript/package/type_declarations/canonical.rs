//! One private module owns all generated nominal classes and original type bindings.
mod codec;
use super::super::super::{
    family_source::{self, FamilyInput},
    names::own_text,
    native_types::*,
    text::*,
    tokens::Tokens,
};
use super::aliases;
use crate::semantic::render::typescript::package::assembly::{collect, json::Json};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    graph::OriginId,
    render_control::SourceTypeRenderErrorV1,
    request::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, SymbolBindingV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) const PATH: &str = "lwy-types.ts";
pub(in crate::semantic::render::typescript::package) const IMPORT: &str = "#lwy/lwy-types.js";
pub(in crate::semantic::render::typescript::package) const PROFILE: &str = "LwyTypeProfile";
pub(in crate::semantic::render::typescript::package) const OWNERS: &str = "LwyTypeOwners";
pub(in crate::semantic::render::typescript::package) const CREATE: &str = "createLwyTypes";

pub(in crate::semantic::render::typescript::package) fn emit(
    input: &FamilyInput<'_>,
    imports: [&NativePackageRef; 3],
    support: Support<'_, '_>,
    origin: OriginId,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    emit_impl(input, imports, support, origin, draft, false, owner)
}

pub(in crate::semantic::render::typescript::package) fn emit_v2(
    input: &FamilyInput<'_>,
    imports: [&NativePackageRef; 3],
    support: Support<'_, '_>,
    origin: OriginId,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    emit_impl(input, imports, support, origin, draft, true, owner)
}

pub(in crate::semantic::render::typescript::package) struct Support<'a, 't> {
    pub(in crate::semantic::render::typescript::package) support: &'a [TypeScriptTokenV1<'t>],
    pub(in crate::semantic::render::typescript::package) codec_support:
        &'a [super::super::super::support_images::CodecSupport],
}
fn emit_impl(
    input: &FamilyInput<'_>,
    imports: [&NativePackageRef; 3],
    support: Support<'_, '_>,
    origin: OriginId,
    draft: &mut Draft,
    public: bool,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let Support {
        support,
        codec_support,
    } = support;
    let aliases = aliases::plan(owner.request(), input.types.len(), owner)?;
    let mut tokens = Tokens::new();
    for (namespace, package) in [
        (input.namespaces.runtime, imports[0]),
        (input.namespaces.values, imports[1]),
        (input.namespaces.standard, imports[2]),
    ] {
        tokens.syntax("import * as ", owner)?;
        tokens.identifier(namespace, owner)?;
        tokens.syntax(" from ", owner)?;
        tokens.string(&package.public_entry, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    for token in support {
        tokens.push(*token, owner)?;
    }
    family_source::declarations(&mut tokens, input, 0, owner)?;
    aliases::source(&aliases, input, &mut tokens, owner)?;
    tokens.syntax("export interface ", owner)?;
    tokens.identifier(PROFILE, owner)?;
    tokens.syntax("{", owner)?;
    family_source::profile(&mut tokens, input, owner)?;
    family_source::tuple_names(&mut tokens, input, owner)?;
    tokens.syntax("}\n", owner)?;
    let has_codecs = if public {
        family_source::codec_selection_types_v2(&mut tokens, input, owner)?
    } else {
        family_source::codec_selection_types(&mut tokens, input, owner)?
    };
    tokens.syntax("export function ", owner)?;
    tokens.identifier(CREATE, owner)?;
    tokens.syntax("(binder:", owner)?;
    qualified(
        &mut tokens,
        input.namespaces.runtime,
        "GeneratedModuleBinderV1",
        owner,
    )?;
    tokens.syntax(",profile:", owner)?;
    tokens.identifier(PROFILE, owner)?;
    if has_codecs {
        tokens.syntax(",codecs:LwyCodecSelections", owner)?;
        if public {
            tokens.syntax(",codecLimits:", owner)?;
            qualified(
                &mut tokens,
                input.namespaces.runtime,
                "CodecSupportLimitsV1",
                owner,
            )?;
        }
    }
    tokens.syntax("):", owner)?;
    qualified(&mut tokens, input.namespaces.values, "Result", owner)?;
    tokens.syntax("<{readonly binder:", owner)?;
    qualified(
        &mut tokens,
        input.namespaces.runtime,
        "GeneratedModuleBinderV1",
        owner,
    )?;
    tokens.syntax(";readonly profile:", owner)?;
    tokens.identifier(PROFILE, owner)?;
    if has_codecs {
        tokens.syntax(";readonly codecs:LwyCodecSelections", owner)?;
    }
    if public && has_codecs {
        tokens.syntax(";readonly codecSupport:Readonly<Record<string,", owner)?;
        qualified(
            &mut tokens,
            input.namespaces.runtime,
            "CodecSupportBindingsV1",
            owner,
        )?;
        tokens.syntax(">>", owner)?;
    }
    tokens.syntax(";readonly representations:", owner)?;
    tokens.identifier(input.representations_name, owner)?;
    tokens.syntax(";readonly bindings:{", owner)?;
    for ty in input.types {
        owner.unit()?;
        tokens.syntax("readonly ", owner)?;
        tokens.string(ty.name, owner)?;
        tokens.syntax(":", owner)?;
        family_source::binding_type(&mut tokens, ty, input, owner)?;
        tokens.syntax(";", owner)?;
    }
    for image in input.support {
        owner.unit()?;
        if matches!(
            image.kind,
            super::super::super::support_images::SupportKind::Metadata
        ) {
            continue;
        }
        tokens.syntax("readonly ", owner)?;
        tokens.string(&image.names.local, owner)?;
        tokens.syntax(":", owner)?;
        family_source::support_binding_type(&mut tokens, image, input, owner)?;
        tokens.syntax(";", owner)?;
    }
    tokens.syntax("}},", owner)?;
    qualified(
        &mut tokens,
        input.namespaces.runtime,
        "GeneratedBindErrorV1",
        owner,
    )?;
    tokens.syntax(">{\n", owner)?;
    if public && has_codecs {
        codec::owner(&mut tokens, input, owner)?;
    }
    if public {
        family_source::registrations_with_codecs_v2(&mut tokens, input, codec_support, owner)?;
    } else {
        family_source::registrations_with_codecs(&mut tokens, input, codec_support, owner)?;
    }
    if public && has_codecs {
        codec::mapping(&mut tokens, input, owner)?;
    }
    tokens.syntax("return ", owner)?;
    qualified(&mut tokens, input.namespaces.values, "ok", owner)?;
    tokens.syntax("({binder,profile", owner)?;
    if has_codecs {
        tokens.syntax(",codecs", owner)?;
    }
    if public && has_codecs {
        tokens.syntax(",codecSupport", owner)?;
    }
    tokens.syntax(",representations,bindings:{", owner)?;
    for (index, ty) in input.types.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.string(ty.name, owner)?;
        tokens.syntax(":", owner)?;
        tokens.identifier(ty.binding, owner)?;
        tokens.syntax(".value", owner)?;
    }
    let mut support_first = input.types.is_empty();
    for image in input.support {
        owner.unit()?;
        if matches!(
            image.kind,
            super::super::super::support_images::SupportKind::Metadata
        ) {
            continue;
        }
        if !support_first {
            tokens.syntax(",", owner)?;
        }
        support_first = false;
        tokens.string(&image.names.local, owner)?;
        tokens.syntax(":", owner)?;
        family_source::image_binding(
            &mut tokens,
            super::super::super::signature_plan::ReferencePlan::Supplied(
                &image.definition.reference,
            ),
            input,
            owner,
        )?;
    }
    tokens.syntax("}});}\nexport type ", owner)?;
    tokens.identifier(OWNERS, owner)?;
    tokens.syntax("=Extract<ReturnType<typeof ", owner)?;
    tokens.identifier(CREATE, owner)?;
    tokens.syntax(">,{kind:\"ok\"}>[\"value\"];\n", owner)?;
    let tokens = tokens.finish();
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin,
        }],
        owner,
    )?;
    let digest = owner.digest(&text.bytes)?;
    let path = Json::text(PATH, owner)?;
    let request = owner.request();
    aliases::collect(&aliases, &path, &digest, &text.marked_spans, draft, owner)?;
    let (symbols, bindings, mut mappings) = owner.with_wire(
        request,
        |k| {
            let count = input.types.len();
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut symbols = Vec::new();
            let mut bindings = Vec::new();
            let mut mappings = Vec::new();
            symbols.try_reserve_exact(count).map_err(|_| E::Limit)?;
            bindings.try_reserve_exact(count).map_err(|_| E::Limit)?;
            mappings.try_reserve_exact(count).map_err(|_| E::Limit)?;
            for (index, ty) in input.types.iter().enumerate() {
                k.unit()?;
                let mut selected = None;
                for span in &text.marked_spans {
                    k.unit()?;
                    if span.label as usize == index {
                        selected = Some(&span.span);
                    }
                }
                let span = selected.ok_or(E::SymbolMismatch)?;
                let target = EmittedSymbol {
                    module: vec![own_text("lwyTypes", k)?],
                    name: own_text(ty.name, k)?,
                    artifact: k.copy(&path)?,
                };
                symbols.push(TypeSymbol {
                    key: SymbolKey {
                        ty: ty.source.id,
                        role: SymbolRole::Type,
                        member: None,
                    },
                    target: k.copy(&target)?,
                });
                bindings.push(SymbolBindingV1 {
                    target,
                    declaration_start: span.start,
                    declaration_end: span.end,
                    origin: ty.source.origin,
                    helpers: vec![],
                });
                mappings.push(GeneratedMapping {
                    artifact: k.copy(&path)?,
                    artifact_content: k.copy(&digest)?,
                    generated: ByteRange {
                        start: span.start,
                        end: span.end,
                    },
                    origins: vec![ty.source.origin],
                    role: MappingRole::Declaration,
                });
            }
            Ok((symbols, bindings, mappings))
        },
        rejected,
    )?;
    let mut origins = reserve(
        input
            .types
            .len()
            .checked_add(1)
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
        owner,
    )?;
    origins.push(origin);
    for ty in input.types {
        owner.unit()?;
        let mut seen = false;
        for prior in &origins {
            owner.unit()?;
            seen |= *prior == ty.source.origin;
        }
        if !seen {
            origins.push(ty.source.origin);
        }
    }
    for (index, image) in input.support.iter().enumerate() {
        owner.unit()?;
        let mapping = owner.with_wire(
            request,
            |k| {
                let label = input
                    .types
                    .len()
                    .checked_add(request.graph.aliases.len())
                    .and_then(|n| n.checked_add(index))
                    .ok_or(E::Limit)?;
                let label = u32::try_from(label).map_err(|_| E::Limit)?;
                let span = k
                    .find(&text.marked_spans, &label, |span| &span.label)?
                    .ok_or(E::SymbolMismatch)?;
                Ok(GeneratedMapping {
                    artifact: k.copy(&path)?,
                    artifact_content: k.copy(&digest)?,
                    generated: ByteRange {
                        start: span.span.start,
                        end: span.span.end,
                    },
                    origins: vec![image.definition.origin],
                    role: MappingRole::Declaration,
                })
            },
            rejected,
        )?;
        collect::append(&mut mappings, [mapping], 1, owner)?;
        let mut seen = false;
        for prior in &origins {
            owner.unit()?;
            seen |= *prior == image.definition.origin;
        }
        if !seen {
            collect::append(&mut origins, [image.definition.origin], 1, owner)?;
        }
    }
    aliases::origins(&aliases, &mut origins, owner)?;
    collect::artifact(
        draft,
        ArtifactFile {
            path,
            bytes: text.bytes,
            content: digest,
            kind: ArtifactKind::TargetSource,
            media_type: Json::text("text/typescript", owner)?,
            origin_ids: origins,
        },
        origin,
        owner,
    )?;
    let (types, projection) = draft.parts();
    let count = symbols.len();
    collect::append(&mut types.rendered.symbols, symbols, count, owner)?;
    let count = bindings.len();
    collect::append(&mut projection.symbol_bindings, bindings, count, owner)?;
    let count = mappings.len();
    collect::append(&mut types.rendered.origins.mappings, mappings, count, owner)
}
