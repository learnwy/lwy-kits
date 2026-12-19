use crate::semantic::render::rust::text::{self, Text};
use crate::semantic::{
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(super) fn validate(plan: &TargetPackagePlanV1, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if plan.package.ecosystem != PackageEcosystemV1::Cargo
        || plan.symbol_limit == 0
        || plan.dependencies.len() != 1
    {
        return Err(E::RequestMismatch);
    }
    identifier(&plan.package.public_entry, k)?;
    identity(&plan.package.identity, k)?;
    version(&plan.package.version, k)?;
    let core = &plan.dependencies[0];
    if core.ecosystem != PackageEcosystemV1::Cargo
        || !k.equal(&core.identity, &"lwy-app-core".to_owned())?
        || !k.equal(&core.public_entry, &"lwy_app_core".to_owned())?
        || !k.equal(&core.version, &"0.1.0".to_owned())?
    {
        return Err(E::HelperMismatch);
    }
    if k.compare_bytes(plan.package.public_entry.as_bytes(), b"lwy_app_core")?
        .is_eq()
    {
        return Err(E::SymbolMismatch);
    }
    for root in &plan.module_roots {
        k.unit()?;
        if !k.compare_bytes(root.path.as_bytes(), b"src")?.is_eq() {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}
fn identity(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.is_empty() {
        return Err(E::Encoding);
    }
    for (i, b) in value.bytes().enumerate() {
        k.unit()?;
        if !(b.is_ascii_lowercase() || (i > 0 && (b.is_ascii_digit() || b == b'-' || b == b'_'))) {
            return Err(E::Encoding);
        }
    }
    Ok(())
}
pub(super) fn identifier(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    identity(value, k)?;
    k.ident(value)?;
    for reserved in [
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod",
        "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while",
    ] {
        if k.compare_bytes(value.as_bytes(), reserved.as_bytes())?
            .is_eq()
        {
            return Err(E::SymbolMismatch);
        }
    }
    Ok(())
}
fn version(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut count = 0;
    for part in value.split('.') {
        k.unit()?;
        if part.is_empty() || (part.len() > 1 && part.starts_with('0')) {
            return Err(E::Encoding);
        }
        for b in part.bytes() {
            k.unit()?;
            if !b.is_ascii_digit() {
                return Err(E::Encoding);
            }
        }
        if part.parse::<u64>().is_err() {
            return Err(E::Encoding);
        }
        count += 1;
    }
    if count != 3 {
        return Err(E::Encoding);
    }
    Ok(())
}
pub(super) fn source(
    plan: &TargetPackagePlanV1,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("[package]\nname = ", k)?;
    out.literal(&plan.package.identity, k)?;
    out.push("\nversion = ", k)?;
    out.literal(&plan.package.version, k)?;
    out.push(
        "\nedition = \"2024\"\nrust-version = \"1.85\"\n\n[lib]\nname = ",
        k,
    )?;
    out.literal(&plan.package.public_entry, k)?;
    out.push("\npath = \"src/lib.rs\"\n\n[dependencies]\nlwy-app-core = { version = \"=0.1.0\", default-features = false }\n", k)
}
pub(super) fn bytes(plan: &TargetPackagePlanV1, k: &mut Kernel<'_, '_>) -> Result<Vec<u8>, E> {
    text::encode(k, |o, k| source(plan, o, k))
}
