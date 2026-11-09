//! Kotlin factory packaging uses the selected binary artifact, separately from package content.
use super::*;
use crate::semantic::target_binding_plan::{GeneratedBodyProfileModeV1, GeneratedBodyProfileV1};
use crate::semantic::target_resource::ArtifactRefV1;

/// Original profile and runtime inputs supplied by the checked source producer. Emission
/// validates their byte association; it does not authenticate a package or issue a Source token.
pub struct KotlinFactoryTypesInputV1<'a> {
    /// Original executable-factory profile and its selected factory-link contract.
    pub profile: &'a GeneratedBodyProfileV1<'a>,
    /// Exact accepted Kotlin body-runtime ABI revision.
    pub runtime_contract: &'a crate::semantic::graph::Revision,
    /// Exact captured Kotlin body-runtime contract bytes.
    pub runtime_contract_bytes: &'a [u8],
    /// Actual captured APP package/import identities selected by this profile.
    pub runtime_packages: &'a [NativePackageRef],
    /// Original captured manifest whose digest selects all three package imports.
    pub runtime_manifest_bytes: &'a [u8],
    /// Selected runtime JAR artifact identity, byte count and confined package path.
    pub runtime_jar: &'a ArtifactRefV1,
    /// Actual selected runtime JAR bytes checked against the artifact identity.
    pub runtime_jar_bytes: &'a [u8],
}

pub(in crate::semantic::render::kotlin) fn validate(
    request: &TypeEmissionRequest,
    plan: &TargetPackagePlanV1,
    input: &KotlinFactoryTypesInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let link = input.profile.factory_link.ok_or(E::RequestMismatch)?;
    let jar_content = k.digest(input.runtime_jar_bytes)?;
    let runtime_content = k.digest(input.runtime_contract_bytes)?;
    if input.profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory
        || !k.equal(input.profile.profile, &plan.profile)?
        || !k.equal(input.profile.contract, &link.contract)?
        || input.profile.contract.component != "lwy.lang.kotlin-generated-factory-link"
        || (
            input.profile.contract.major,
            input.profile.contract.minor,
            input.profile.contract.patch,
        ) != (1, 0, 0)
        || input.runtime_contract.component != "lwy.app.kotlin-body-runtime-abi"
        || input.runtime_contract.major != 1
        || input.runtime_contract.minor != 0
        || input.runtime_contract.patch != 0
        || !k.equal(&runtime_content, &input.runtime_contract.content)?
        || input.runtime_jar.kind != crate::semantic::symbol::ArtifactKind::Resource
        || input.runtime_jar.bytes != input.runtime_jar_bytes.len() as u64
        || !k.equal(&jar_content, &input.runtime_jar.content)?
    {
        return Err(E::RequestMismatch);
    }
    k.path(&input.runtime_jar.path)?;
    let core = plan.dependencies.first().ok_or(E::RequestMismatch)?;
    let manifest = k.digest(input.runtime_manifest_bytes)?;
    if !k.equal(&manifest, &core.content)? {
        return Err(E::Integrity);
    }
    if plan.package.ecosystem != PackageEcosystemV1::Gradle
        || plan.dependencies.len() != 3
        || input.runtime_packages.len() != 3
        || plan.symbol_limit == 0
    {
        return Err(E::RequestMismatch);
    }
    for entry in [
        "learnwy.app.values",
        "learnwy.app.runtime",
        "learnwy.app.std",
    ] {
        let mut found = false;
        for dependency in &plan.dependencies {
            k.unit()?;
            if dependency.ecosystem != PackageEcosystemV1::Gradle
                || !k.equal(&dependency.identity, &core.identity)?
                || !k.equal(&dependency.version, &core.version)?
                || !k.equal(&dependency.content, &core.content)?
            {
                return Err(E::RequestMismatch);
            }
            if k.compare_bytes(dependency.public_entry.as_bytes(), entry.as_bytes())?
                .is_eq()
            {
                let mut captured = 0;
                for original in input.runtime_packages {
                    k.unit()?;
                    if k.equal(original, dependency)? {
                        captured += 1;
                    }
                }
                if found || captured != 1 {
                    return Err(E::RequestMismatch);
                }
                found = true;
            }
        }
        if !found {
            return Err(E::RequestMismatch);
        }
    }
    if !k
        .compare_bytes(core.identity.as_bytes(), b"learnwy:lwy-app-core")?
        .is_eq()
        || plan.package.identity == core.identity
    {
        return Err(E::RequestMismatch);
    }
    let (group, artifact) = plan.package.identity.split_once(':').ok_or(E::Encoding)?;
    super::token(group, k)?;
    super::token(artifact, k)?;
    super::token(&plan.package.version, k)?;
    k.ident(&plan.package.public_entry)?;
    for module in &request.module_names {
        k.unit()?;
        let [name] = module.target.as_slice() else {
            return Err(E::ProjectionMismatch);
        };
        if !k.equal(name, &plan.package.public_entry)? {
            return Err(E::ProjectionMismatch);
        }
    }
    for root in &plan.module_roots {
        k.unit()?;
        if !k
            .compare_bytes(root.path.as_bytes(), SOURCE_ROOT.as_bytes())?
            .is_eq()
            || k.find(&request.module_names, &root.module, |m| &m.module)?
                .is_none()
        {
            return Err(E::ProjectionMismatch);
        }
    }
    Ok(())
}

pub(in crate::semantic::render::kotlin) fn build(
    plan: &TargetPackagePlanV1,
    input: &KotlinFactoryTypesInputV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<u8>, E> {
    let (group, _) = plan.package.identity.split_once(':').ok_or(E::Encoding)?;
    text::encode(k, |out, k| {
        out.push(include_str!("../build.gradle.kts.in"), k)?;
        out.push("group = \"", k)?;
        out.push(group, k)?;
        out.push("\"\nversion = \"", k)?;
        out.push(&plan.package.version, k)?;
        out.push("\"\nval coreSha256 = \"", k)?;
        out.push(&input.runtime_jar.content.0, k)?;
        out.push("\"\n", k)?;
        out.push(include_str!("../core.gradle.kts.in"), k)
    })
}
