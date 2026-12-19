//! SwiftPM registry selections remain explicit; the consumer owns resolution.
use super::text::{self, Text};
use crate::semantic::{
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

pub(in crate::semantic::render::swift) fn validate(
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.unit()?;
    if plan.package.ecosystem != PackageEcosystemV1::Swiftpm || plan.symbol_limit == 0 {
        return Err(E::RequestMismatch);
    }
    identifier(&plan.package.public_entry, k)?;
    if k.compare_bytes(plan.package.public_entry.as_bytes(), b"LwyAppCore")?
        .is_eq()
    {
        return Err(E::HelperMismatch);
    }
    let mut core = 0;
    for dependency in &plan.dependencies {
        k.unit()?;
        if dependency.ecosystem != PackageEcosystemV1::Swiftpm {
            return Err(E::HelperMismatch);
        }
        identifier(&dependency.public_entry, k)?;
        registry_identity(&dependency.identity, k)?;
        version(&dependency.version, k)?;
        if k.compare_bytes(dependency.public_entry.as_bytes(), b"LwyAppCore")?
            .is_eq()
        {
            core += 1;
        }
    }
    k.order(&plan.dependencies, |dependency| &dependency.identity)?;
    if core != 1 {
        return Err(E::HelperMismatch);
    }
    for root in &plan.module_roots {
        k.path(&root.path)?;
    }
    Ok(())
}

// Prefixing escaped identifiers is unnecessary at this boundary: package entry
// tokens are names supplied by the caller. Reject Swift keywords explicitly.
pub(in crate::semantic::render::swift) fn identifier(
    value: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.ident(value)?;
    for word in [
        "Any",
        "Self",
        "Type",
        "Protocol",
        "actor",
        "associatedtype",
        "as",
        "async",
        "await",
        "borrowing",
        "break",
        "case",
        "catch",
        "class",
        "consuming",
        "continue",
        "convenience",
        "copy",
        "defer",
        "deinit",
        "didSet",
        "distributed",
        "do",
        "dynamic",
        "else",
        "enum",
        "extension",
        "fallthrough",
        "false",
        "fileprivate",
        "final",
        "for",
        "func",
        "get",
        "guard",
        "if",
        "import",
        "in",
        "indirect",
        "infix",
        "init",
        "inout",
        "internal",
        "is",
        "isolated",
        "lazy",
        "let",
        "macro",
        "mutating",
        "nil",
        "nonisolated",
        "nonmutating",
        "open",
        "operator",
        "optional",
        "override",
        "package",
        "postfix",
        "precedencegroup",
        "prefix",
        "private",
        "protocol",
        "public",
        "repeat",
        "required",
        "rethrows",
        "return",
        "self",
        "set",
        "some",
        "static",
        "struct",
        "subscript",
        "super",
        "switch",
        "throw",
        "throws",
        "true",
        "try",
        "typealias",
        "unowned",
        "var",
        "weak",
        "where",
        "while",
        "willSet",
    ] {
        if k.compare_bytes(value.as_bytes(), word.as_bytes())?.is_eq() {
            return Err(E::SymbolMismatch);
        }
    }
    Ok(())
}

fn registry_identity(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut components = 0;
    for component in value.split('.') {
        k.unit()?;
        if component.is_empty() {
            return Err(E::HelperMismatch);
        }
        for (index, byte) in component.bytes().enumerate() {
            k.unit()?;
            if !(byte.is_ascii_lowercase()
                || (index > 0 && (byte.is_ascii_digit() || byte == b'-')))
            {
                return Err(E::HelperMismatch);
            }
        }
        components += 1;
    }
    if components != 2 {
        return Err(E::HelperMismatch);
    }
    Ok(())
}

fn version(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    // Validate before publication; the manifest is not a parser/error fallback.
    let mut lane = VersionLane::Core;
    let mut component = 0u8;
    let mut length = 0u64;
    let mut number = 0u64;
    let mut leading_zero = false;
    let mut numeric = true;
    for byte in value.bytes() {
        k.unit()?;
        match lane {
            VersionLane::Core => {
                if byte.is_ascii_digit() {
                    if length > 0 && leading_zero {
                        return Err(E::HelperMismatch);
                    }
                    if length == 0 {
                        leading_zero = byte == b'0';
                    }
                    number = number
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(u64::from(byte - b'0')))
                        .ok_or(E::HelperMismatch)?;
                    if number > i64::MAX as u64 {
                        return Err(E::HelperMismatch);
                    }
                    length += 1;
                } else if byte == b'.' && component < 2 && length > 0 {
                    component += 1;
                    length = 0;
                    number = 0;
                    leading_zero = false;
                } else if component == 2 && length > 0 && (byte == b'-' || byte == b'+') {
                    lane = if byte == b'-' {
                        VersionLane::Prerelease
                    } else {
                        VersionLane::Build
                    };
                    length = 0;
                    leading_zero = false;
                    numeric = true;
                } else {
                    return Err(E::HelperMismatch);
                }
            }
            VersionLane::Prerelease | VersionLane::Build => {
                if byte.is_ascii_alphanumeric() || byte == b'-' {
                    if length == 0 {
                        leading_zero = byte == b'0';
                    }
                    numeric &= byte.is_ascii_digit();
                    length += 1;
                } else if byte == b'.' || (byte == b'+' && matches!(lane, VersionLane::Prerelease))
                {
                    if length == 0
                        || (matches!(lane, VersionLane::Prerelease)
                            && numeric
                            && leading_zero
                            && length > 1)
                    {
                        return Err(E::HelperMismatch);
                    }
                    if byte == b'+' {
                        lane = VersionLane::Build;
                    }
                    length = 0;
                    leading_zero = false;
                    numeric = true;
                } else {
                    return Err(E::HelperMismatch);
                }
            }
        }
    }
    if length == 0
        || (matches!(lane, VersionLane::Core) && component != 2)
        || (matches!(lane, VersionLane::Prerelease) && numeric && leading_zero && length > 1)
    {
        return Err(E::HelperMismatch);
    }
    Ok(())
}

enum VersionLane {
    Core,
    Prerelease,
    Build,
}

pub(in crate::semantic::render::swift) fn source(
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    text::encode(k, |out, k| manifest(plan, out, k))
}

fn manifest(plan: &TargetPackagePlanV1, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("// swift-tools-version: 6.2\nimport PackageDescription\n\nlet package = Package(\n    name: ", k)?;
    out.literal(&plan.package.identity, k)?;
    out.push(
        ",\n    platforms: [.macOS(.v14)],\n    products: [.library(name: ",
        k,
    )?;
    out.literal(&plan.package.public_entry, k)?;
    out.push(", targets: [", k)?;
    out.literal(&plan.package.public_entry, k)?;
    out.push("])],\n    dependencies: [\n", k)?;
    for dependency in &plan.dependencies {
        k.unit()?;
        out.push("        .package(id: ", k)?;
        out.literal(&dependency.identity, k)?;
        out.push(", exact: ", k)?;
        out.literal(&dependency.version, k)?;
        out.push("),\n", k)?;
    }
    out.push("    ],\n    targets: [.target(name: ", k)?;
    out.literal(&plan.package.public_entry, k)?;
    out.push(", dependencies: [\n", k)?;
    for dependency in &plan.dependencies {
        k.unit()?;
        out.push("        .product(name: ", k)?;
        out.literal(&dependency.public_entry, k)?;
        out.push(", package: ", k)?;
        out.literal(&dependency.identity, k)?;
        out.push("),\n", k)?;
    }
    out.push("    ], path: ", k)?;
    out.literal(&root(plan, k)?, k)?;
    out.push(")],\n    swiftLanguageModes: [.v6]\n)\n", k)
}

pub(in crate::semantic::render::swift) fn root(
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    if let Some(first) = plan.module_roots.first() {
        for root in &plan.module_roots {
            k.unit()?;
            if !k.equal(&root.path, &first.path)? {
                return Err(E::ProjectionMismatch);
            }
        }
        return k.copy(&first.path);
    }
    text::string(k, |out, k| {
        out.push("Sources/", k)?;
        out.push(&plan.package.public_entry, k)
    })
}
