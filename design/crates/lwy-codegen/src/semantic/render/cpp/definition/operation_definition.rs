//! Ordinary operation expectations come from the original plan; declaration spans come later.
use crate::semantic::render::cpp::{
    contract::value_root::CppValueRootSelectionV1,
    pipeline::{
        driver::wire_error,
        emission_ir::{CppArgumentsV1, CppResultV1, CppTargetEmissionV1},
        planning::{CppRequiredOperationV1, PreparedCppLibraryV1},
    },
};
use crate::semantic::{
    graph::*, render_control::*, target_binding_plan::*, target_resource::*, target_types::*,
};

/// Independent original operation definition, without candidate spans or digests.
pub struct CppOperationDefinitionV1<'a> {
    operation: CppRequiredOperationV1<'a>,
    package: &'a TargetPackagePlanV1,
    factory: TargetSymbol,
    factory_origin: OriginId,
    implementation: TargetSymbol,
    member_path: Vec<String>,
}
/// Actual writer declarations matched to one previously selected operation definition.
pub struct CppOperationDeclarationsV1 {
    factory: GeneratedBodyDeclarationV1,
    implementation: GeneratedBodyDeclarationV1,
    member_path: Vec<String>,
    operation: TypeOperationV1,
    port: crate::semantic::render::cpp::graph::ports::CppValuePortV1,
}
impl PreparedCppLibraryV1<'_, '_> {
    /// Select an ordinary definition from this library's original operation plan.
    pub fn select_ordinary_with_work_v1<'s>(
        &'s self,
        operation: CppRequiredOperationV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOperationDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.original_request(),
            |_| {
                if !std::ptr::eq(operation.request, self.original_request())
                    || !matches!(
                        (
                            operation.operation.role,
                            operation.arguments,
                            operation.result
                        ),
                        (
                            ValueOperationRoleV1::Clone
                                | ValueOperationRoleV1::Equal
                                | ValueOperationRoleV1::Update
                                | ValueOperationRoleV1::Make
                                | ValueOperationRoleV1::CaseMake
                                | ValueOperationRoleV1::Project
                                | ValueOperationRoleV1::MatchView,
                            CppArgumentsV1::Values,
                            CppResultV1::ValueCall
                        ) | (
                            ValueOperationRoleV1::Release,
                            CppArgumentsV1::Values,
                            CppResultV1::Release
                        ) | (
                            ValueOperationRoleV1::Compare,
                            CppArgumentsV1::Order,
                            CppResultV1::OrderCall
                        ) | (
                            ValueOperationRoleV1::Make,
                            CppArgumentsV1::Literal(_)
                                | CppArgumentsV1::Range
                                | CppArgumentsV1::Sequence
                                | CppArgumentsV1::Map
                                | CppArgumentsV1::Set,
                            CppResultV1::ValueCall
                        )
                    )
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(())
            },
            wire_error,
        )?;
        self.select_operation_with_work_v1(operation, work)
    }
    pub(in crate::semantic::render::cpp) fn select_operation_with_work_v1<'s>(
        &'s self,
        operation: CppRequiredOperationV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOperationDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.original_request(),
            |k| {
                if !std::ptr::eq(operation.request, self.original_request())
                    || !self.owns(&operation)
                {
                    return Err(TargetResourceReadErrorV1::RequestMismatch);
                }
                let factories = self
                    .family_factories()
                    .ok_or(TargetResourceReadErrorV1::MissingReference)?;
                let expected = &factories[0];
                k.admit_items(4)?;
                let implementation = TargetSymbol {
                    package: k.copy(&self.package().package)?,
                    module: k.copy(&operation.operation.target.module)?,
                    name: k.copy(&operation.operation.target.name)?,
                    kind: TargetSymbolKindV1::Function,
                };
                let mut module = Vec::new();
                module
                    .try_reserve_exact(expected.module.len())
                    .map_err(|_| TargetResourceReadErrorV1::Limit)?;
                for part in expected.module {
                    module.push(token(part, k)?);
                }
                let factory = TargetSymbol {
                    package: k.copy(&self.package().package)?,
                    module,
                    name: token(expected.name, k)?,
                    kind: TargetSymbolKindV1::StaticFunction,
                };
                Ok(CppOperationDefinitionV1 {
                    member_path: vec![k.copy(&operation.operation.target.name)?],
                    operation,
                    package: self.package(),
                    factory,
                    factory_origin: expected.origin,
                    implementation,
                })
            },
            wire_error,
        )
    }
}
impl CppOperationDefinitionV1<'_> {
    /// Original selected operation and its physical convention.
    pub fn operation(&self) -> &CppRequiredOperationV1<'_> {
        &self.operation
    }
    /// Independently selected family factory export.
    pub fn factory(&self) -> &TargetSymbol {
        &self.factory
    }
    /// Construct only this selected definition, never a complete admission table.
    pub fn definition<'s>(
        &'s self,
        roots: &'s CppValueRootSelectionV1<'_>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        let wrapper = roots.ordinary_adapter(&self.operation, representations, work)?;
        self.definition_using(wrapper, work)
    }
    pub(in crate::semantic::render::cpp) fn definition_using<'s>(
        &'s self,
        wrapper: GeneratedBodyAdapterInputV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            self.operation.request,
            |k| {
                let GeneratedBodySignatureV1::TypeOperation(signature) = wrapper.signature else {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                };
                if !k.equal(signature, &self.operation.operation.signature)?
                    || wrapper.binding.convention != self.operation.operation.signature.convention
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(())
            },
            wire_error,
        )?;
        let op = self.operation.operation;
        Ok(GeneratedBodyDefinitionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: op.type_id,
                role: op.role,
                member: op.member.as_deref(),
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&op.signature),
            factory: &self.factory,
            implementation: &self.implementation,
            member_path: &self.member_path,
            wrapper,
            helpers: &[],
            control: None,
            origin: self.operation.origin,
        })
    }
    /// Join original expected operation to a declaration in the exact prepared resource.
    pub fn declarations_with_work_v1(
        &self,
        emission: &CppTargetEmissionV1<'_>,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppOperationDeclarationsV1, SourceTypeRenderErrorV1> {
        emission.check_package_with_work_v1(self.package, work)?;
        work.with_wire(
            self.operation.request,
            |k| {
                if !k.equal(
                    &emission.selected_package().package,
                    &self.implementation.package,
                )? {
                    return Err(TargetResourceReadErrorV1::RequestMismatch);
                }
                Ok(())
            },
            wire_error,
        )?;
        let resource = prepared.read_with_work(work)?;
        let mut selected = None;
        for operation in &resource.types.api.operations {
            let equal = work.with_wire(
                self.operation.request,
                |k| k.equal(operation, self.operation.operation),
                wire_error,
            )?;
            if equal {
                if selected.is_some() {
                    return work.reject(wire_error(TargetResourceReadErrorV1::DuplicateKey));
                }
                selected = Some(operation);
            }
        }
        let operation = selected.ok_or_else(|| {
            SourceTypeRenderErrorV1::Rejected(wire_error(
                TargetResourceReadErrorV1::MissingReference,
            ))
        })?;
        let actual = emission.operation(operation, prepared, work)?;
        work.with_wire(
            self.operation.request,
            |k| {
                if actual.arguments != self.operation.arguments
                    || actual.result != self.operation.result
                    || actual.port != self.operation.port
                    || actual.origin != self.operation.origin
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                let mut factory = None;
                for candidate in emission.family_factories() {
                    k.unit()?;
                    if k.equal(&candidate.target.module, &self.factory.module)?
                        && k.equal(&candidate.target.name, &self.factory.name)?
                    {
                        if factory.is_some() {
                            return Err(TargetResourceReadErrorV1::DuplicateKey);
                        }
                        if candidate.origin != self.factory_origin {
                            return Err(TargetResourceReadErrorV1::HelperMismatch);
                        }
                        factory = Some(candidate);
                    }
                }
                let factory = factory.ok_or(TargetResourceReadErrorV1::MissingReference)?;
                Ok(CppOperationDeclarationsV1 {
                    operation: k.copy(actual.operation)?,
                    port: actual.port,
                    member_path: vec![k.copy(&actual.operation.target.name)?],
                    factory: GeneratedBodyDeclarationV1 {
                        target: TargetSymbol {
                            package: k.copy(&emission.selected_package().package)?,
                            module: k.copy(&factory.target.module)?,
                            name: k.copy(&factory.target.name)?,
                            kind: TargetSymbolKindV1::StaticFunction,
                        },
                        emitted: k.copy(&factory.target)?,
                        span: k.copy(&factory.span)?,
                        origin: factory.origin,
                        visibility: TargetVisibilityV1::Public,
                        kind: GeneratedBodyDeclarationKindV1::FactoryExport,
                    },
                    implementation: GeneratedBodyDeclarationV1 {
                        target: TargetSymbol {
                            package: k.copy(&emission.selected_package().package)?,
                            module: k.copy(&actual.operation.target.module)?,
                            name: k.copy(&actual.operation.target.name)?,
                            kind: TargetSymbolKindV1::Function,
                        },
                        emitted: k.copy(&actual.operation.target)?,
                        span: k.copy(&actual.span)?,
                        origin: actual.origin,
                        visibility: actual.operation.visibility,
                        kind: GeneratedBodyDeclarationKindV1::Implementation,
                    },
                })
            },
            wire_error,
        )
    }
}

fn token(
    value: &str,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<String, TargetResourceReadErrorV1> {
    k.admit_items(value.len() as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(value.len())
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    out.push_str(value);
    Ok(out)
}

impl CppOperationDeclarationsV1 {
    /// Actual factory declaration joined to the composed artifact.
    pub fn factory(&self) -> &GeneratedBodyDeclarationV1 {
        &self.factory
    }
    /// Actual implementation declaration joined to the composed artifact.
    pub fn implementation(&self) -> &GeneratedBodyDeclarationV1 {
        &self.implementation
    }
    /// Actual emitted associations use the real writer's member path and spans.
    pub fn emission<'s>(
        &'s self,
        selected: &'s CppOperationDefinitionV1<'_>,
        roots: &'s CppValueRootSelectionV1<'_>,
        representations: &'s [GeneratedBodyRepresentationInputV1<'s>],
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyEmissionV1<'s>, SourceTypeRenderErrorV1> {
        selected.definition(roots, representations, work)?;
        let wrapper =
            roots.actual_adapter(self.port, &self.operation.signature, representations, work)?;
        self.emission_using(selected, wrapper, work)
    }
    pub(in crate::semantic::render::cpp) fn actual_operation(&self) -> &TypeOperationV1 {
        &self.operation
    }
    pub(in crate::semantic::render::cpp) fn actual_port(
        &self,
    ) -> crate::semantic::render::cpp::graph::ports::CppValuePortV1 {
        self.port
    }
    pub(in crate::semantic::render::cpp) fn emission_using<'s>(
        &'s self,
        selected: &'s CppOperationDefinitionV1<'_>,
        wrapper: GeneratedBodyAdapterInputV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<GeneratedBodyEmissionV1<'s>, SourceTypeRenderErrorV1> {
        work.with_wire(
            selected.operation.request,
            |k| {
                if !k.equal(&self.operation, selected.operation.operation)?
                    || self.port != selected.operation.port
                    || !k.equal(&self.factory.target, &selected.factory)?
                    || !k.equal(&self.implementation.target, &selected.implementation)?
                    || !k.equal(&self.member_path, &selected.member_path)?
                    || self.implementation.origin != selected.operation.origin
                    || self.factory.origin != selected.factory_origin
                {
                    return Err(TargetResourceReadErrorV1::HelperMismatch);
                }
                Ok(())
            },
            wire_error,
        )?;
        selected.definition_using(wrapper, work)?;
        Ok(GeneratedBodyEmissionV1 {
            entry: GeneratedBodyEntryV1::TypeOperation {
                type_id: self.operation.type_id,
                role: self.operation.role,
                member: self.operation.member.as_deref(),
            },
            signature: GeneratedBodySignatureV1::TypeOperation(&self.operation.signature),
            factory: &self.factory,
            implementation: &self.implementation,
            member_path: &self.member_path,
            wrapper,
            helpers: &[],
            control: None,
            private_hash: None,
        })
    }
}

/// Compatibility names for the original Clone-only selector.
pub type CppCloneDefinitionV1<'a> = CppOperationDefinitionV1<'a>;
/// Compatibility declaration evidence for the original Clone selector.
pub type CppCloneDeclarationsV1 = CppOperationDeclarationsV1;
impl PreparedCppLibraryV1<'_, '_> {
    /// Select only a Clone operation through the ordinary definition path.
    pub fn select_clone_with_work_v1<'s>(
        &'s self,
        operation: CppRequiredOperationV1<'s>,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppCloneDefinitionV1<'s>, SourceTypeRenderErrorV1> {
        if operation.operation.role != ValueOperationRoleV1::Clone {
            return work.reject(wire_error(TargetResourceReadErrorV1::HelperMismatch));
        }
        self.select_ordinary_with_work_v1(operation, work)
    }
}

/// Existing ordinary selectors retain their source-compatible names.
pub type CppOrdinaryDefinitionV1<'a> = CppOperationDefinitionV1<'a>;
/// Declaration evidence shared by all ordinary operation selectors.
pub type CppOrdinaryDeclarationsV1 = CppOperationDeclarationsV1;
