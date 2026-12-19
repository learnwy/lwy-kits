//! Original Types factory export and actual composed-artifact declaration.
use crate::semantic::render::cpp::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_resource::*,
    target_types::*,
};
/// Independent Types family factory export selected before emission.
pub struct CppTypeFactoryDefinitionV1<'a> {
    request: &'a TypeEmissionRequest,
    package: &'a TargetPackagePlanV1,
    export: TargetSymbol,
    origin: OriginId,
}
/// Actual family factory declaration joined to the composed artifact.
pub struct CppTypeFactoryDeclarationV1 {
    declaration: GeneratedBodyDeclarationV1,
}
fn rejected(e: TargetResourceReadErrorV1) -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(crate::semantic::render::cpp::pipeline::driver::wire_error(
        e,
    ))
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Types::declare is selected by the original library, before its bytes exist.
    pub fn select_type_factory_with_work_v1<'s>(
        &'s self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppTypeFactoryDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        let [factory, _] = self
            .family_factories()
            .ok_or_else(|| rejected(TargetResourceReadErrorV1::MissingReference))?;
        work.with_wire(
            self.original_request(),
            |k| {
                let mut module = Vec::new();
                k.admit_items(factory.module.len() as u64)?;
                module
                    .try_reserve_exact(factory.module.len())
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                for part in factory.module {
                    k.admit_items(part.len() as u64)?;
                    let mut text = String::new();
                    text.try_reserve_exact(part.len())
                        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                    text.push_str(part);
                    module.push(text);
                }
                k.admit_items(factory.name.len() as u64)?;
                let mut name = String::new();
                name.try_reserve_exact(factory.name.len())
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                name.push_str(factory.name);
                Ok(CppTypeFactoryDefinitionV1 {
                    request: self.original_request(),
                    package: self.package(),
                    origin: factory.origin,
                    export: TargetSymbol {
                        package: k.copy(&self.package().package)?,
                        module,
                        name,
                        kind: TargetSymbolKindV1::StaticFunction,
                    },
                })
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )
    }
}
impl CppTypeFactoryDefinitionV1<'_> {
    /// Build the original factory requirement against the accepted profile contract.
    pub fn requirement<'s>(
        &'s self,
        contract: &'s Revision,
    ) -> GeneratedBodyFactoryRequirementV1<'s> {
        GeneratedBodyFactoryRequirementV1 {
            export: &self.export,
            signature_contract: contract,
            origin: self.origin,
        }
    }
    /// Read the actual factory even for an empty operation module. Header digest,
    /// declaration range, package and original provenance must all match.
    pub fn declaration_with_work_v1(
        &self,
        emission: &CppTargetEmissionV1<'_>,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppTypeFactoryDeclarationV1, SourceTypeRenderErrorV1> {
        emission.check_package_with_work_v1(self.package, work)?;
        let resource = prepared.read_with_work(work)?;
        work.with_wire(
            self.request,
            |k| {
                let mut selected = None;
                for actual in emission.family_factories() {
                    k.unit()?;
                    if k.equal(&actual.target.module, &self.export.module)?
                        && k.equal(&actual.target.name, &self.export.name)?
                    {
                        if selected.is_some() {
                            return Err(TargetResourceReadErrorV1::DuplicateKey);
                        }
                        if actual.origin != self.origin {
                            return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                        }
                        selected = Some(actual);
                    }
                }
                let actual = selected.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let original = k
                    .find(
                        &emission.types().rendered.files,
                        &actual.target.artifact,
                        |f| &f.path,
                    )?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let file = k
                    .find(
                        &resource.types.rendered.files,
                        &actual.target.artifact,
                        |f| &f.path,
                    )?
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                if !k.equal(&file.content, &original.content)?
                    || actual.span.start >= actual.span.end
                    || actual.span.end > file.bytes.len() as u64
                {
                    return Err(TargetResourceReadErrorV1::Integrity);
                }
                Ok(CppTypeFactoryDeclarationV1 {
                    declaration: GeneratedBodyDeclarationV1 {
                        target: TargetSymbol {
                            package: k.copy(&emission.selected_package().package)?,
                            module: k.copy(&actual.target.module)?,
                            name: k.copy(&actual.target.name)?,
                            kind: TargetSymbolKindV1::StaticFunction,
                        },
                        emitted: k.copy(&actual.target)?,
                        span: k.copy(&actual.span)?,
                        origin: actual.origin,
                        visibility: TargetVisibilityV1::Public,
                        kind: GeneratedBodyDeclarationKindV1::FactoryExport,
                    },
                })
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )
    }
}
impl CppTypeFactoryDeclarationV1 {
    /// Borrow the actual composed-artifact factory declaration.
    pub fn declaration(&self) -> &GeneratedBodyDeclarationV1 {
        &self.declaration
    }
    /// Build actual factory input evidence under the accepted profile contract.
    pub fn factory_input<'s>(
        &'s self,
        selected: &'s CppTypeFactoryDefinitionV1<'_>,
        contract: &'s Revision,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyFactoryInputV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            selected.request,
            |k| {
                if !k.equal(&selected.export, &self.declaration.target)?
                    || selected.origin != self.declaration.origin
                {
                    return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                }
                Ok(())
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )?;
        Ok(GeneratedBodyFactoryInputV1 {
            private_hash_calls: &[],
            export: &selected.export,
            signature_contract: contract,
            declaration: &self.declaration,
        })
    }
    /// Bind the selected executable profile and actual entry links to this
    /// factory. Whole-target admission still validates the complete closure.
    pub fn link<'s>(
        &'s self,
        selected: &CppTypeFactoryDefinitionV1<'_>,
        binding: &'s TargetRequestBindingV1,
        profile: &GeneratedBodyProfileV1<'s>,
        entries: &'s [GeneratedBodyEntryLinkInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyLinkInputV1<'s>, SourceTypeRenderErrorV1> {
        let capability = profile
            .factory_link
            .ok_or_else(|| rejected(TargetResourceReadErrorV1::MissingReference))?;
        work.with_wire(
            selected.request,
            |k| {
                if profile.mode != GeneratedBodyProfileModeV1::ExecutableFactory
                    || !k.equal(profile.profile, &selected.package.profile)?
                    || !k.equal(&binding.profile, &selected.package.profile.revision)?
                    || !k.equal(profile.contract, &capability.contract)?
                    || !k.equal(&selected.export, &self.declaration.target)?
                    || selected.origin != self.declaration.origin
                {
                    return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                }
                Ok(())
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )?;
        Ok(GeneratedBodyLinkInputV1 {
            binding,
            profile: profile.profile,
            contract: profile.contract,
            capability,
            factory: &self.declaration,
            entries,
        })
    }
    /// Candidate links consume actual emission IR; expected definitions remain
    /// separate inputs to private finalization. No rows are inferred from names.
    pub fn entries<'s>(
        &'s self,
        selected: &CppTypeFactoryDefinitionV1<'_>,
        emissions: &'s [GeneratedBodyEmissionV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<GeneratedBodyEntryLinkInputV1<'s>>, SourceTypeRenderErrorV1> {
        work.admit_items(emissions.len() as u64)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(emissions.len())
            .map_err(|_| rejected(TargetResourceReadErrorV1::Limit))?;
        work.with_wire(
            selected.request,
            |k| {
                if !k.equal(&selected.export, &self.declaration.target)?
                    || selected.origin != self.declaration.origin
                {
                    return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                }
                for actual in emissions {
                    k.unit()?;
                    if !k.equal(&actual.factory.target, &self.declaration.target)?
                        || !k.equal(&actual.factory.emitted, &self.declaration.emitted)?
                        || !k.equal(&actual.factory.span, &self.declaration.span)?
                        || actual.factory.origin != self.declaration.origin
                        || actual.factory.visibility != self.declaration.visibility
                        || actual.factory.kind != self.declaration.kind
                    {
                        return Err(TargetResourceReadErrorV1::ProjectionMismatch);
                    }
                    entries.push(GeneratedBodyEntryLinkInputV1 {
                        entry: actual.entry,
                        signature: actual.signature,
                        implementation: actual.implementation,
                        member_path: actual.member_path,
                        wrapper: actual.wrapper,
                        helpers: actual.helpers,
                        control: actual.control,
                        private_hash: actual.private_hash,
                    });
                }
                Ok(())
            },
            crate::semantic::render::cpp::pipeline::driver::wire_error,
        )?;
        Ok(entries)
    }
}
