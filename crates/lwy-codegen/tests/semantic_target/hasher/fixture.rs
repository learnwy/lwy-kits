//! Synthetic independently approved structural inputs.
use super::*;
pub(super) struct HashFixture {
    pub(super) request: TypeEmissionRequest,
    pub(super) types: TargetTypesV1,
    pub(super) projection: TargetResourceProjectionV1,
    pub(super) structural: TargetRenderOptionsV1,
    pub(super) inputs: TargetResourceInputsV1,
    pub(super) issuer: TargetHelperBindingV1,
    pub(super) key: HelperKeyV1,
    pub(super) approved: Revision,
    pub(super) hasher: RenderSymbolId,
}
impl HashFixture {
    pub(super) fn new() -> Self {
        let (mut request, mut types, mut projection) = fixture(None);
        let mut structural = composition_options(&request, &projection);
        let hasher = symbol("MHasher", DeclarationKind::Record);
        let unit = symbol("AUnit", DeclarationKind::Alias);
        let signature = DeclSignature {
            type_parameters: vec![],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
            parameters: vec![],
            returns: DeclType::Named {
                symbol: hasher.clone(),
                args: vec![],
            },
            return_ownership: ReturnOwnership::Value,
            call_mode: DeclCallMode::Sync,
            effects: vec![],
        };
        let contract = HelperContract {
            id: "internalHasher".into(),
            revision: revision("issuer"),
            public_entry: structural.package.package.public_entry.clone(),
            symbols: vec![HelperSymbol {
                id: "issue".into(),
                signature: signature.clone(),
                abi: None,
            }],
            algorithm_revision: revision("algorithm"),
            data_revisions: vec![],
            catalogue_leaves: vec!["fixture/hash".into()],
            transitive: vec![],
        };
        let requirement = HelperRequirement {
            contract_id: contract.id.clone(),
            revision: contract.revision.clone(),
            symbols: vec!["issue".into()],
        };
        let issuer = TargetHelperBindingV1 {
            requirement: requirement.clone(),
            symbol_id: "issue".into(),
            declaration: signature.clone(),
            target: TargetSymbol {
                package: structural.package.package.clone(),
                module: vec!["fixture".into()],
                name: "internalHasher".into(),
                kind: TargetSymbolKindV1::Function,
            },
            abi: BoundaryAbi::LanguageModule {
                contract: revision("binding"),
            },
            convention: TargetConventionV1::Leaf,
            contract: revision("binding"),
        };
        let key = HelperKeyV1 {
            contract_id: contract.id.clone(),
            revision: contract.revision.clone(),
            symbol: "issue".into(),
        };
        request.helper_contracts.push(contract);
        structural.bindings.push(issuer.clone());
        for declaration in [&hasher, &unit] {
            projection.declarations.push(DeclarationBindingV1 {
                symbol: declaration.clone(),
                origin: OriginId(1),
                body: DeclarationBodyV1::Type {
                    type_parameters: vec![],
                    const_parameters: vec![],
                    codec_profile_parameters: vec![],
                },
            });
        }
        projection.declarations.push(DeclarationBindingV1 {
            symbol: symbol("internalHasher", DeclarationKind::Function),
            origin: OriginId(1),
            body: DeclarationBodyV1::Callable { signature },
        });
        let inputs = TargetResourceInputsV1 {
            declarations: projection.declarations.clone(),
            support_types: vec![SupportTypeDefinitionV1 {
                reference: TargetTypeRefV1::Library {
                    declaration: unit.clone(),
                    arguments: vec![],
                },
                origin: OriginId(1),
                derives: vec![],
                shape: ProjectedTypeShapeV1::Scalar(ScalarKind::Unit),
            }],
        };
        let operation = &mut types.api.operations[0];
        operation.role = ValueOperationRoleV1::HashInternal;
        operation.visibility = TargetVisibilityV1::CompilerPrivate;
        operation.signature = ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            parameters: vec![
                TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(17)),
                    ownership: Ownership::Borrow,
                },
                TargetParameterV1 {
                    r#type: TargetTypeRefV1::Library {
                        declaration: hasher.clone(),
                        arguments: vec![],
                    },
                    ownership: Ownership::Borrow,
                },
            ],
            returns: TargetTypeRefV1::Library {
                declaration: unit,
                arguments: vec![],
            },
            return_ownership: ReturnOwnership::Value,
            convention: TargetConventionV1::Leaf,
        };
        operation.ownership = vec![Ownership::Borrow, Ownership::Borrow];
        types.api.requirements.push(requirement.clone());
        types.rendered.helper_requirements.push(requirement);
        projection.symbol_bindings[1].helpers.push(key.clone());
        projection.helper_imports.push(HelperImportV1 {
            key: key.clone(),
            declaration: issuer.declaration.clone(),
            abi: None,
            convention: issuer.convention,
            package: package(),
            public_entry: issuer.target.package.public_entry.clone(),
            module: issuer.target.module.clone(),
            name: issuer.target.name.clone(),
        });
        Self {
            request,
            types,
            projection,
            structural,
            inputs,
            issuer,
            key,
            approved: revision("representation-A"),
            hasher,
        }
    }
    pub(super) fn declaration(&self) -> &DeclarationBindingV1 {
        self.inputs
            .declarations
            .iter()
            .find(|d| d.symbol == self.hasher)
            .unwrap()
    }
    pub(super) fn with_input<T>(
        &self,
        selected_revision: &Revision,
        run: impl FnOnce(
            &InternalHasherSupportInputsV1<'_>,
            &TargetTypeAssemblyOptionsV1<'_>,
            &RenderValidationContext,
        ) -> T,
    ) -> T {
        let approved = [InternalHasherRepresentationApprovalV1 {
            declaration: self.declaration(),
            argument_issuer: &self.issuer,
            representation_contract: &self.approved,
        }];
        let context = InternalHasherAdmissionContextV1 {
            binding: &self.projection.binding,
            profile: &self.structural.package.profile,
            approved: &approved,
        };
        let selected = [InternalHasherSupportSelectionV1 {
            declaration: &self.hasher,
            origin: OriginId(1),
            argument_issuer: &self.key,
            representation_contract: selected_revision,
        }];
        let input = InternalHasherSupportInputsV1 {
            selected: &selected,
            admission: &context,
        };
        let options = TargetTypeAssemblyOptionsV1 {
            structural: &self.structural,
            binding: &self.projection.binding,
            resource_inputs: &self.inputs,
            internal_hasher: Some(&input),
        };
        let validation = RenderValidationContext {
            semantics: self.request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        run(&input, &options, &validation)
    }
    pub(super) fn assemble(
        &self,
        selected_revision: &Revision,
    ) -> Result<ArtifactFile, SourceTypeRenderErrorV1> {
        self.with_input(selected_revision, |_, options, validation| {
            let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            };
            let mut owner = SourceTargetWorkV1::new(&self.request, &control, None)?;
            let closure = target_definition_closure_from_assembly_with_work_v1(
                &self.request,
                &self.types.api,
                options,
                validation,
                &mut owner,
            )?;
            let mut projection = self.projection.clone();
            projection.declarations = closure.declarations;
            projection.definitions = closure.definitions;
            projection.type_map = closure.type_map;
            for (link, operation) in projection
                .operation_links
                .iter_mut()
                .zip(&self.types.api.operations)
            {
                link.definition = projection
                    .type_map
                    .iter()
                    .find(|entry| entry.type_id == operation.type_id)
                    .unwrap()
                    .definition;
            }

            let prepared = prepare_target_types_with_work_v1(
                &self.request,
                &self.types,
                &projection,
                options,
                validation,
                &mut owner,
            )?;
            let view = prepared.read_with_work(&mut owner)?;
            Ok(view.types.rendered.files.last().unwrap().clone())
        })
    }
}
