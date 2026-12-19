use super::{
    debug_support, shape,
    text::{self, Text},
};
use crate::semantic::{
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};
mod factory;
pub use factory::KotlinFactoryTypesInputV1;
pub(super) use factory::{build as build_factory, validate as validate_factory};

pub(super) const SOURCE_ROOT: &str = "src/main/kotlin";
pub(super) const PROFILE: &str = "kotlin-jvm17";

pub(super) fn validate(
    request: &TypeEmissionRequest,
    plan: &TargetPackagePlanV1,
    debug: Option<debug_support::Plan>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let [core] = plan.dependencies.as_slice() else {
        return Err(E::RequestMismatch);
    };
    if plan.package.ecosystem != PackageEcosystemV1::Gradle
        || core.ecosystem != PackageEcosystemV1::Gradle
        || plan.symbol_limit == 0
        || !matches_text(&plan.profile.id, PROFILE, k)?
        || !matches_text(&core.identity, "learnwy:lwy-app-core", k)?
        || !matches_text(&core.version, "0.1.0", k)?
        || !matches_text(&core.public_entry, "learnwy.app.values", k)?
    {
        return Err(E::RequestMismatch);
    }
    let entry = &plan.package.public_entry;
    // Keep this subset in one package disjoint from Kotlin, Java and APP packages.
    if !entry.starts_with("lwy_") {
        return Err(E::SymbolMismatch);
    }
    k.ident(entry)?;
    if plan.package.identity.len() > 257 || entry.len() > 128 || core.content.0.len() != 64 {
        return Err(E::Encoding);
    }
    for byte in core.content.0.bytes() {
        k.unit()?;
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return Err(E::Encoding);
        }
    }
    let (group, artifact) = plan.package.identity.split_once(':').ok_or(E::Encoding)?;
    token(group, k)?;
    token(artifact, k)?;
    if matches_text(&plan.package.identity, "learnwy:lwy-app-core", k)? {
        return Err(E::RequestMismatch);
    }
    token(&plan.package.version, k)?;
    for module in &request.module_names {
        k.unit()?;
        let [target, suffix @ ..] = module.target.as_slice() else {
            return Err(E::ProjectionMismatch);
        };
        if !matches_text(target, entry, k)? {
            return Err(E::ProjectionMismatch);
        }
        let mut expected = None;
        if let Some(debug) = debug {
            for id in [debug.limits, debug.size_error] {
                let nominal = shape::find(&request.graph.nodes, id, k)?
                    .shape
                    .identity()
                    .ok_or(E::ProjectionMismatch)?;
                if k.equal(&nominal.declaration.module, &module.module)? {
                    expected = debug.module_suffix(id);
                }
            }
        }
        match (suffix, expected) {
            ([], None) => {}
            ([actual], Some(expected)) if matches_text(actual, expected, k)? => {}
            _ => return Err(E::ProjectionMismatch),
        }
    }
    for root in &plan.module_roots {
        k.unit()?;
        if !matches_text(&root.path, SOURCE_ROOT, k)?
            || k.find(&request.module_names, &root.module, |m| &m.module)?
                .is_none()
        {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}

fn matches_text(a: &str, b: &str, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    Ok(k.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq())
}

fn token(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.len() > 128
        || !value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
    {
        return Err(E::Encoding);
    }
    for b in value.bytes() {
        k.unit()?;
        if !(b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')) {
            return Err(E::Encoding);
        }
    }
    Ok(())
}

pub(super) fn settings(plan: &TargetPackagePlanV1, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    let (_, artifact) = plan.package.identity.split_once(':').ok_or(E::Encoding)?;
    text::encode(k, |out, k| {
        out.push(include_str!("settings.gradle.kts.in"), k)?;
        out.push("rootProject.name = \"", k)?;
        out.push(artifact, k)?;
        out.push("\"\n", k)
    })
}

pub(super) fn build(plan: &TargetPackagePlanV1, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    let (group, _) = plan.package.identity.split_once(':').ok_or(E::Encoding)?;
    text::encode(k, |out: &mut Text, k| {
        out.push(include_str!("build.gradle.kts.in"), k)?;
        out.push("group = \"", k)?;
        out.push(group, k)?;
        out.push("\"\nversion = \"", k)?;
        out.push(&plan.package.version, k)?;
        out.push("\"\nval coreSha256 = \"", k)?;
        out.push(&plan.dependencies[0].content.0, k)?;
        out.push("\"\n", k)?;
        out.push(include_str!("core.gradle.kts.in"), k)
    })
}
