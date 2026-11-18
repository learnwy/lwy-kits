//! Package namespace exports preserve selected modules and their public factory names.
use super::super::super::{names, text::*, tokens::Tokens};
use super::{collect, json::Json};
use crate::semantic::render::typescript::package::core::{model::*, placements};
use crate::semantic::render::typescript::package::type_declarations::canonical;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::TargetRenderOptionsV1,
};
mod namespaces;
pub(in crate::semantic::render::typescript::package) struct Module<'a> {
    pub parts: &'a Vec<String>,
    pub import: String,
    pub local: String,
}

pub(in crate::semantic::render::typescript::package) fn emit(
    body: crate::semantic::render::typescript::package::core::body::Body<'_, '_>,
    options: &TargetRenderOptionsV1,
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let origin = body.factories()[0].origin;
    let mut modules: Vec<Module<'_>> = reserve(body.factories().len(), owner)?;
    let request = owner.request();
    for factory in body.factories() {
        owner.unit()?;
        let mut previous = false;
        for module in &modules {
            owner.unit()?;
            previous |= owner.with_wire(
                request,
                |k| k.equal(module.parts, &factory.export.module),
                rejected,
            )?;
        }
        if previous {
            continue;
        }
        let path = placements::factory_path(factory.export, options, owner)?;
        let stem = path
            .get(..path.len().saturating_sub(3))
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::SymbolMismatch)))?;
        let import = Json::path("#lwy/", stem, ".js", owner)?;
        let local = owner.with_wire(
            request,
            |k| names::indexed("lwyModule", modules.len(), k),
            rejected,
        )?;
        modules.push(Module {
            parts: &factory.export.module,
            import,
            local,
        });
    }
    let mut tokens = Tokens::new();
    tokens.syntax("export * as lwyTypes from ", owner)?;
    tokens.string(canonical::IMPORT, owner)?;
    tokens.syntax(";\nexport {createLwyTypes} from ", owner)?;
    tokens.string(canonical::IMPORT, owner)?;
    tokens.syntax(
        ";\nexport type {LwyTypeOwners,LwyTypeProfile,LwyRepresentations} from ",
        owner,
    )?;
    tokens.string(canonical::IMPORT, owner)?;
    tokens.syntax(";\n", owner)?;
    let mut has_codec_program = false;
    for definition in body.definitions() {
        owner.unit()?;
        has_codec_program |= matches!(
            definition.entry,
            crate::semantic::target_binding_plan::GeneratedBodyEntryV1::CodecOperation { .. }
        );
    }
    if has_codec_program {
        tokens.syntax("export type {LwyCodecSelections} from ", owner)?;
        tokens.string(canonical::IMPORT, owner)?;
        tokens.syntax(";\n", owner)?;
        tokens.syntax("export * as lwyCodecs from ", owner)?;
        tokens.string("#lwy/lwy-codecs.js", owner)?;
        tokens.syntax(";\n", owner)?;
    }
    for module in &modules {
        owner.unit()?;
        tokens.syntax("import * as ", owner)?;
        tokens.identifier(&module.local, owner)?;
        tokens.syntax(" from ", owner)?;
        tokens.string(&module.import, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    namespaces::emit(&modules, body, &mut tokens, owner)?;
    let tokens = tokens.finish();
    let emitted = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin,
        }],
        owner,
    )?;
    let content = owner.digest(&emitted.bytes)?;
    let mut origins = reserve(1, owner)?;
    origins.push(origin);
    collect::artifact(
        draft,
        ArtifactFile {
            path: Json::text("index.ts", owner)?,
            bytes: emitted.bytes,
            content,
            kind: ArtifactKind::TargetSource,
            media_type: Json::text("text/typescript", owner)?,
            origin_ids: origins,
        },
        origin,
        owner,
    )
}
