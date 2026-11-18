//! Normal ESM package exports bind actual emitted modules and explicit dependencies.
use super::super::super::work::EmissionWork;
use crate::semantic::render::typescript::package::core::{model::*, output::TypeDraft};
use super::{collect, json::Json};
use crate::semantic::{
    graph::OriginId, render_control::SourceTypeRenderErrorV1, symbol::*,
    target_resource::TargetResourceReadErrorV1 as E, target_types::*,
};

pub(in crate::semantic::render::typescript::package) fn emit<'r>(
    options: &TargetRenderOptionsV1,
    draft: &mut Draft,
    origin: OriginId,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    emit_types(options, &mut draft.output, Some(origin), owner)
}
pub(in crate::semantic::render::typescript::package) fn emit_types<'r>(
    options: &TargetRenderOptionsV1,
    output: &mut TypeDraft,
    origin: Option<OriginId>,
    owner: &mut impl EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let package = manifest(options, output.read(), owner)?;
    let config = Json::text("tsconfig.json", owner)?;
    let config_bytes = b"{\"compilerOptions\":{\"target\":\"ES2022\",\"module\":\"NodeNext\",\"moduleResolution\":\"NodeNext\",\"strict\":true,\"exactOptionalPropertyTypes\":true,\"noUncheckedIndexedAccess\":true,\"noEmitOnError\":true,\"declaration\":true,\"declarationMap\":true,\"sourceMap\":true,\"inlineSources\":false,\"rootDir\":\".\",\"outDir\":\"dist\"},\"include\":[\"**/*.ts\"],\"exclude\":[\"dist\",\"node_modules\"]}\n";
    let mut buffer = owner.buffer(config_bytes.len() as u64)?;
    owner.append(&mut buffer, config_bytes)?;
    let config_bytes = owner.finish(buffer)?;
    for (path, bytes) in [
        (Json::text("package.json", owner)?, package),
        (config, config_bytes),
    ] {
        let content = owner.digest(&bytes)?;
        let mut origins = reserve(usize::from(origin.is_some()), owner)?;
        if let Some(origin) = origin {
            origins.push(origin);
        }
        collect::type_artifact(
            output,
            ArtifactFile {
                path,
                bytes,
                content,
                kind: ArtifactKind::Resource,
                media_type: Json::text("application/json", owner)?,
                origin_ids: origins,
            },
            origin,
            owner,
        )?;
    }
    Ok(())
}
fn manifest<'r>(
    options: &TargetRenderOptionsV1,
    types: &TargetTypesV1,
    owner: &mut impl EmissionWork<'r>,
) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
    if options.package.package.ecosystem != PackageEcosystemV1::Npm {
        return owner.reject(rejected(E::HelperMismatch));
    }
    let mut json = Json::new(owner)?;
    json.raw(b"{\"name\":", owner)?;
    json.string(&options.package.package.identity, owner)?;
    json.raw(b",\"version\":", owner)?;
    json.string(&options.package.package.version, owner)?;
    json.raw(b",\"type\":\"module\",\"imports\":{\"#lwy/*.js\":{\"types\":\"./*.ts\",\"default\":\"./dist/*.js\"}},\"exports\":{", owner)?;
    let mut first = true;
    let mut export_keys: Vec<String> = reserve(types.rendered.files.len(), owner)?;
    // Public exports are a finite projection of real source artifacts. Internal
    // owner modules have no public alias; imports stay inside this same package.
    for file in &types.rendered.files {
        owner.unit()?;
        if !matches!(file.kind, ArtifactKind::Header | ArtifactKind::TargetSource) {
            continue;
        }
        let path = file.path.as_str();
        let suffix = path
            .as_bytes()
            .get(path.len().saturating_sub(3)..)
            .unwrap_or_default();
        if !owner.compare_bytes(suffix, b".ts")?.is_eq() {
            continue;
        }
        let stem = &path[..path.len() - 3];
        if owner.compare_bytes(stem.as_bytes(), b"lwy-types")?.is_eq() {
            continue;
        }
        if !first {
            json.raw(b",", owner)?;
        }
        first = false;
        let declaration_input = file.kind == ArtifactKind::Header && stem.ends_with(".d");
        let declaration_stem = if declaration_input {
            stem.strip_suffix(".d")
                .filter(|prefix| !prefix.is_empty() && !prefix.ends_with('/'))
                .unwrap_or(stem)
        } else {
            stem
        };
        let key = if owner
            .compare_bytes(declaration_stem.as_bytes(), b"index")?
            .is_eq()
        {
            Json::text(".", owner)?
        } else {
            Json::path("./", declaration_stem, "", owner)?
        };
        for previous in &export_keys {
            owner.unit()?;
            if owner
                .compare_bytes(previous.as_bytes(), key.as_bytes())?
                .is_eq()
            {
                return owner.reject(rejected(E::SymbolMismatch));
            }
        }
        let types = if declaration_input {
            Json::path("./", path, "", owner)?
        } else {
            Json::path("./dist/", declaration_stem, ".d.ts", owner)?
        };
        let javascript = Json::path("./dist/", stem, ".js", owner)?;
        json.string(&key, owner)?;
        json.raw(b":{\"types\":", owner)?;
        json.string(&types, owner)?;
        if file.kind == ArtifactKind::TargetSource {
            json.raw(b",\"default\":", owner)?;
            json.string(&javascript, owner)?;
        }
        json.raw(b"}", owner)?;
        export_keys.push(key);
    }
    json.raw(b"},\"dependencies\":{", owner)?;
    let mut first = true;
    for (index, dependency) in options.package.dependencies.iter().enumerate() {
        owner.unit()?;
        if dependency.ecosystem != PackageEcosystemV1::Npm {
            return owner.reject(rejected(E::HelperMismatch));
        }
        let mut previous = false;
        for old in &options.package.dependencies[..index] {
            owner.unit()?;
            if owner
                .compare_bytes(old.identity.as_bytes(), dependency.identity.as_bytes())?
                .is_eq()
            {
                if !owner
                    .compare_bytes(old.version.as_bytes(), dependency.version.as_bytes())?
                    .is_eq()
                    || !owner
                        .compare_bytes(old.content.0.as_bytes(), dependency.content.0.as_bytes())?
                        .is_eq()
                {
                    return owner.reject(rejected(E::HelperMismatch));
                }
                previous = true;
            }
        }
        if previous {
            continue;
        }
        if !first {
            json.raw(b",", owner)?;
        }
        first = false;
        json.string(&dependency.identity, owner)?;
        json.raw(b":", owner)?;
        json.string(&dependency.version, owner)?;
    }
    json.raw(b"}}\n", owner)?;
    json.finish(owner)
}
