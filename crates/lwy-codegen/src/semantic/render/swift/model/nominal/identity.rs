//! Preserve every component of the concrete source identity and exact UTF-8 keys.
use super::*;

pub(super) fn bytes(s: &str, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("Array(", k)?;
    out.literal(s, k)?;
    out.push(".utf8)", k)
}
fn optional(s: Option<&str>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    match s {
        Some(s) => bytes(s, out, k),
        None => out.push("nil", k),
    }
}
fn segments(parts: &[String], out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("[", k)?;
    for (i, part) in parts.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        bytes(part, out, k)?;
    }
    out.push("]", k)
}
pub(super) fn source(
    model: &Model<'_>,
    identity: super::super::value::Identity<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let d = &identity.declaration;
    let p = &d.module.package;
    let v = &p.version;
    out.push("CoreNominalIdentity(declaration: CoreNominalDeclaration(package: CoreNominalPackage(name: ", k)?;
    bytes(&p.name, out, k)?;
    out.push(", version: CoreNominalVersion(major: ", k)?;
    out.unsigned(u64::from(v.major), k)?;
    out.push(", minor: ", k)?;
    out.unsigned(u64::from(v.minor), k)?;
    out.push(", patch: ", k)?;
    out.unsigned(u64::from(v.patch), k)?;
    out.push(", prerelease: ", k)?;
    optional(v.prerelease.as_deref(), out, k)?;
    out.push(", build: ", k)?;
    optional(v.build.as_deref(), out, k)?;
    out.push("), source: ", k)?;
    bytes(&p.source.0, out, k)?;
    out.push("), module: ", k)?;
    segments(&d.module.path, out, k)?;
    out.push(", path: ", k)?;
    segments(&d.declaration_path, out, k)?;
    out.push(", kind: ", k)?;
    out.push(
        match d.kind {
            DeclarationKind::Record => ".record",
            DeclarationKind::Enum => ".enumeration",
            DeclarationKind::Union => ".union",
            DeclarationKind::Newtype => ".newtype",
            _ => return Err(E::ProjectionMismatch),
        },
        k,
    )?;
    out.push(", occurrence: ", k)?;
    match d.occurrence {
        Some(n) => out.unsigned(n, k)?,
        None => out.push("nil", k)?,
    }
    out.push("), typeArguments: [", k)?;
    for (i, id) in identity.type_arguments.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        token("t", model.resolve(id, k)?, out, k)?;
        out.push(".reference", k)?;
    }
    out.push("], constArguments: [", k)?;
    for (i, n) in identity.const_arguments.iter().enumerate() {
        k.unit()?;
        if i != 0 {
            out.push(", ", k)?;
        }
        out.unsigned(*n, k)?;
    }
    out.push("])", k)
}
pub(super) fn info(
    name: &str,
    wire: &str,
    access: Visibility,
    optional: bool,
    origin: OriginId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("CoreNominalMemberInfo(sourceName: ", k)?;
    bytes(name, out, k)?;
    out.push(", wireName: ", k)?;
    bytes(wire, out, k)?;
    out.push(", access: ", k)?;
    visibility(access, out, k)?;
    out.push(
        if optional {
            ", optional: true, origin: CoreNominalOrigin(id: "
        } else {
            ", optional: false, origin: CoreNominalOrigin(id: "
        },
        k,
    )?;
    out.unsigned(origin.0, k)?;
    out.push("))", k)
}
pub(super) fn visibility(v: Visibility, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        if v == Visibility::Public {
            ".public"
        } else {
            ".ownerModule"
        },
        k,
    )
}
