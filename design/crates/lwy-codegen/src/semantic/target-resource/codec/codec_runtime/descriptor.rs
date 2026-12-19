//! Bounded descriptor shape checks; source and emitted associations are checked separately.
use super::*;
use crate::semantic::{
    graph::Revision,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::{PackageEcosystemV1, TargetPackagePlanV1, TargetSymbolKindV1},
};

fn exact(actual: &str, expected: &str, k: &mut Kernel<'_, '_>) -> Result<bool, R> {
    Ok(k.compare_bytes(actual.as_bytes(), expected.as_bytes())?
        .is_eq())
}
fn revision(
    value: &Revision,
    component: &str,
    digest: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, R> {
    Ok(value.major == 1
        && value.minor == 0
        && value.patch == 0
        && exact(&value.component, component, k)?
        && exact(&value.content.0, digest, k)?)
}
fn name(kind: CodecRuntimeSignatureV1) -> &'static str {
    use CodecRuntimeSignatureV1::*;
    match kind {
        Family => "bindCodecValueFamilyV1",
        BooleanPrimitive => "bindBooleanCodecPrimitiveV1",
        Workers => "bindCodecWorkersV1",
        CompiledEntry => "selectCompiledCodecEntryV1",
        ScopeLeaf => "useGeneratedLeafV1",
        Declaration => "declareCodecValueV1",
        HostResult => "bindCodecHostResultV1",
        Support => "bindCodecSupportV1",
        SelectedBoundary => "bindCodecSelectedBoundaryV1",
        DynamicBoundary => "bindCodecDynamicBoundaryV1",
    }
}

fn receipt(value: &Revision, k: &mut Kernel<'_, '_>) -> Result<bool, R> {
    if value.major != 1
        || value.minor != 0
        || value.patch != 0
        || !exact(
            &value.component,
            "lwy.app.typescript-codec-runtime-receipt",
            k,
        )?
        || value.content.0.len() != 64
    {
        return Ok(false);
    }
    for byte in value.content.0.bytes() {
        k.unit()?;
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The dedicated captured receipt is part of the original request identity.
pub(in crate::semantic) fn receipt_binding(
    abi: &CodecRuntimeAbiV1,
    binding: &TargetRequestBindingV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    if !k.equal(&binding.profile, &abi.profile.revision)? {
        return Err(R::RequestMismatch);
    }
    let mut count = 0u32;
    for input in &binding.inputs {
        k.unit()?;
        if input.kind == TargetInputKindV1::CodecRuntimeReceipt {
            if !exact(&input.key, "typescript-codec-runtime-abi-receipt", k)?
                || !k.equal(&input.revision, &abi.receipt)?
            {
                return Err(R::RequestMismatch);
            }
            count = count.checked_add(1).ok_or(R::Limit)?;
        }
    }
    if count != 1 {
        return Err(R::RequestMismatch);
    }
    Ok(())
}

/// Validate only the selected descriptor's closed public shape, never source association.
pub(in crate::semantic) fn shape(
    abi: &CodecRuntimeAbiV1,
    package: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), R> {
    if abi.schema_major != 1
        || abi.schema_minor != 0
        || !revision(
            &abi.revision,
            "lwy.app.typescript-codec-runtime-abi",
            "0e070b437a4fd1772f0013bfd632832636c735818fa205b22b0a9ef56b91dad9",
            k,
        )?
        || !receipt(&abi.receipt, k)?
        || !revision(
            &abi.factory_link,
            "lwy.lang.typescript-generated-factory-link",
            "b784e4843b248f011b8ee2f95e3d31e02395e7ab47b2d21ed191264acf7350a1",
            k,
        )?
        || !k.equal(&abi.profile, &package.profile)?
        || abi.exports.len() != 10
    {
        return Err(R::HelperMismatch);
    }
    for (entry, expected) in [
        (&abi.runtime, "@learnwy/app-core/runtime"),
        (&abi.values, "@learnwy/app-core/values"),
        (&abi.standard, "@learnwy/app-core/std"),
    ] {
        k.unit()?;
        if entry.ecosystem != PackageEcosystemV1::Npm
            || !exact(&entry.identity, "@learnwy/app-core", k)?
            || !exact(&entry.public_entry, expected, k)?
            || !k.equal(&entry.version, &abi.runtime.version)?
            || !k.equal(&entry.content, &abi.runtime.content)?
            || !k.contains(&package.dependencies, entry)?
        {
            return Err(R::HelperMismatch);
        }
    }
    for (index, export) in abi.exports.iter().enumerate() {
        k.unit()?;
        if export.target.kind != TargetSymbolKindV1::Function
            || !export.target.module.is_empty()
            || !k.equal(&export.target.package, &abi.runtime)?
            || !k.equal(&export.revision, &abi.revision)?
            || !exact(&export.target.name, name(export.signature), k)?
        {
            return Err(R::HelperMismatch);
        }
        match &export.abi {
            BoundaryAbi::LanguageModule { contract } if k.equal(contract, &abi.revision)? => {}
            _ => return Err(R::HelperMismatch),
        }
        for previous in &abi.exports[..index] {
            k.unit()?;
            if previous.signature == export.signature {
                return Err(R::DuplicateKey);
            }
        }
    }
    Ok(())
}
