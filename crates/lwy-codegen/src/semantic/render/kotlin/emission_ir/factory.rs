//! Retain the selected Kotlin factory recipe and check its declaration on actual B.
use super::*;
use crate::semantic::{
    symbol::{ArtifactFile, ArtifactKind},
    target_binding_plan::{
        GeneratedBodyDeclarationKindV1, GeneratedBodyDeclarationV1,
        GeneratedBodyFactoryRequirementV1, GeneratedBodyProfileModeV1, GeneratedBodyProfileV1,
    },
    target_resource::{ArtifactRefV1, wire::closed_wire::Kernel},
};

pub(super) struct Selection {
    plan: TargetPackagePlanV1,
    contract: Revision,
    runtime_contract: Revision,
    jar: ArtifactRefV1,
}

impl KotlinTargetEmissionV1<'_> {
    pub(in crate::semantic::render::kotlin) fn retain_factory_selection(
        &mut self,
        plan: &TargetPackagePlanV1,
        input: &super::super::package::KotlinFactoryTypesInputV1<'_>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        self.factory = Some(work.with_wire(
            self.request,
            |k| {
                Ok(Selection {
                    plan: k.copy(plan)?,
                    contract: k.copy(input.profile.contract)?,
                    runtime_contract: k.copy(input.runtime_contract)?,
                    jar: k.copy(input.runtime_jar)?,
                })
            },
            driver::wire_error,
        )?);
        Ok(())
    }

    /// Read the same independently selected Kotlin profile and structural package
    /// used to emit the exact JVM recipe. Ordinary rendering cannot supply these facts.
    pub fn check_factory_selection_with_work_v1(
        &self,
        profile: &GeneratedBodyProfileV1<'_>,
        plan: &TargetPackagePlanV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        work.with_wire(
            self.request,
            |k| {
                let original = self.factory.as_ref().ok_or(E::MissingReference)?;
                let capability = profile.factory_link.ok_or(E::MissingReference)?;
                if profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory
                    || !k.equal(profile.profile, &original.plan.profile)?
                    || !k.equal(profile.contract, &original.contract)?
                    || !k.equal(&capability.contract, &original.contract)?
                    || !k.equal(plan, &original.plan)?
                {
                    return Err(E::RequestMismatch);
                }
                Ok(())
            },
            driver::wire_error,
        )
    }

    /// Check candidate metadata against the same Work, real B files and original
    /// factory selection. This lends no finalized, retained or loaded authority.
    pub fn check_factory_declaration_with_work_v1(
        &self,
        original: GeneratedBodyFactoryRequirementV1<'_>,
        declaration: &GeneratedBodyDeclarationV1,
        module: &ArtifactFile,
        plan: &ArtifactFile,
        assembly: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        let actual = assembly.read_with_work(work)?;
        work.with_wire(
            self.request,
            |k| {
                let selection = self.factory.as_ref().ok_or(E::MissingReference)?;
                if !k.equal(
                    &actual.resource.binding().profile,
                    &selection.plan.profile.revision,
                )? || !k.equal(original.signature_contract, &selection.contract)?
                    || !k.equal(&original.export.package, &selection.plan.package)?
                    || !k.equal(original.export, &declaration.target)?
                    || !k.equal(&declaration.target.module, &declaration.emitted.module)?
                    || !k.equal(&declaration.target.name, &declaration.emitted.name)?
                    || !k.equal(&module.path, &declaration.emitted.artifact)?
                    || original.origin != declaration.origin
                    || declaration.kind != GeneratedBodyDeclarationKindV1::FactoryExport
                    || declaration.visibility != TargetVisibilityV1::Public
                    || module.kind != ArtifactKind::TargetSource
                    || plan.kind != ArtifactKind::Resource
                {
                    return Err(E::ProjectionMismatch);
                }
                let mut recipe = None;
                for file in &self.types.rendered.files {
                    k.unit()?;
                    if k.compare_bytes(file.path.as_bytes(), b"build.gradle.kts")?
                        .is_eq()
                    {
                        recipe = Some(file);
                        break;
                    }
                }
                let recipe = recipe.ok_or(E::MissingReference)?;
                for file in [recipe, module, plan] {
                    verify_file(&actual, file, k)?;
                }
                let span = &declaration.span;
                if span.start >= span.end || span.end > module.bytes.len() as u64 {
                    return Err(E::Integrity);
                }
                let bytes =
                    std::str::from_utf8(&module.bytes[span.start as usize..span.end as usize])
                        .map_err(|_| E::Integrity)?;
                k.admit_items(bytes.len() as u64)?;
                let after_name = bytes
                    .strip_prefix("public fun ")
                    .and_then(|rest| rest.strip_prefix(declaration.target.name.as_str()))
                    .ok_or(E::Integrity)?;
                if !after_name.starts_with('(') {
                    return Err(E::Integrity);
                }
                let mut matched = false;
                for mapping in &actual.types.rendered.origins.mappings {
                    k.unit()?;
                    if mapping.role == MappingRole::Declaration
                        && k.equal(&mapping.artifact, &module.path)?
                        && k.equal(&mapping.artifact_content, &module.content)?
                        && k.equal(&mapping.generated, span)?
                        && k.contains(&mapping.origins, &original.origin)?
                    {
                        if matched {
                            return Err(E::DuplicateKey);
                        }
                        matched = true;
                    }
                }
                if !matched || !k.contains(&module.origin_ids, &original.origin)? {
                    return Err(E::MissingReference);
                }
                Ok(())
            },
            driver::wire_error,
        )
    }

    /// Exact selected body contract and runtime artifact retained by the JVM recipe.
    /// Read-only build inputs, separate from APP binary or Source qualification.
    pub fn factory_runtime_with_work_v1(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Option<(&Revision, &ArtifactRefV1)>, SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        Ok(self
            .factory
            .as_ref()
            .map(|selection| (&selection.runtime_contract, &selection.jar)))
    }
}

fn verify_file(
    actual: &crate::semantic::target_resource::PreparedTargetTypesViewV1<'_>,
    expected: &ArtifactFile,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let resource = actual.resource.admitted_data();
    let meta = k
        .find(&resource.artifacts, &expected.path, |file| &file.path)?
        .ok_or(E::MissingReference)?;
    let bytes = actual
        .artifacts
        .get(&expected.path)
        .ok_or(E::MissingReference)?;
    if meta.kind != expected.kind
        || meta.bytes != expected.bytes.len() as u64
        || !k.equal(&meta.content, &expected.content)?
        || !k.equal(&meta.media_type, &expected.media_type)?
        || !k.equal(&meta.origin_ids, &expected.origin_ids)?
        || !k.compare_bytes(bytes, &expected.bytes)?.is_eq()
    {
        return Err(E::Integrity);
    }
    Ok(())
}
