use crate::semantic::render::rust::text::Text;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn source(
    _r: &TypeEmissionRequest,
    identity: &ConcreteTypeIdentity,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let d = &identity.declaration;
    out.push("ConcreteNominalIdentity { package: ", k)?;
    out.literal(&d.module.package.name, k)?;
    out.push(", version: PackageVersion { major: ", k)?;
    let version = &d.module.package.version;
    out.unsigned(u64::from(version.major), k)?;
    out.push(", minor: ", k)?;
    out.unsigned(u64::from(version.minor), k)?;
    out.push(", patch: ", k)?;
    out.unsigned(u64::from(version.patch), k)?;
    out.push(", prerelease: ", k)?;
    optional(version.prerelease.as_deref(), out, k)?;
    out.push(", build: ", k)?;
    optional(version.build.as_deref(), out, k)?;
    out.push(" }", k)?;
    out.push(", source: ", k)?;
    out.literal(&d.module.package.source.0, k)?;
    out.push(", module: ", k)?;
    path(&d.module.path, out, k)?;
    out.push(", declaration: ", k)?;
    path(&d.declaration_path, out, k)?;
    out.push(", kind: NominalKind::", k)?;
    out.push(
        match d.kind {
            DeclarationKind::Record => "Record",
            DeclarationKind::Union => "Union",
            DeclarationKind::Enum => "Enum",
            DeclarationKind::Newtype => "Newtype",
            _ => return Err(E::GraphInvalid),
        },
        k,
    )?;
    out.push(", occurrence: ", k)?;
    match d.occurrence {
        Some(n) => {
            out.push("Some(", k)?;
            out.unsigned(n, k)?;
            out.push(")", k)?;
        }
        None => out.push("None", k)?,
    }
    out.push(", arguments: &[", k)?;
    let mut types = identity.type_arguments.iter();
    let mut lengths = identity.const_arguments.iter();
    for formal in &identity.argument_order {
        k.unit()?;
        match formal {
            NominalArgumentV1::Type => {
                types.next().ok_or(E::GraphInvalid)?;
                out.push("ConcreteArgument::SchemaType,", k)?;
                continue;
            }
            NominalArgumentV1::Length => {
                out.push("ConcreteArgument::Integer(", k)?;
                out.unsigned(*lengths.next().ok_or(E::GraphInvalid)?, k)?;
            }
            NominalArgumentV1::Codec(profile) => {
                out.push("ConcreteArgument::Codec(CodecProfile::", k)?;
                out.push(
                    match profile {
                        CodecProfile::LegacyDeclV1 => "LegacyV1",
                        CodecProfile::CheckedLegacyV1 => "CheckedLegacyV1",
                        CodecProfile::PortableJsonV1 => "PortableJsonV1",
                    },
                    k,
                )?;
            }
        }
        out.push("),", k)?;
    }
    if types.next().is_some() || lengths.next().is_some() {
        return Err(E::GraphInvalid);
    }
    out.push("] }", k)
}

fn optional(value: Option<&str>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    match value {
        Some(v) => {
            out.push("Some(", k)?;
            out.literal(v, k)?;
            out.push(")", k)
        }
        None => out.push("None", k),
    }
}
fn path(values: &[String], out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("&[", k)?;
    for v in values {
        out.literal(v, k)?;
        out.push(",", k)?;
    }
    out.push("]", k)
}
