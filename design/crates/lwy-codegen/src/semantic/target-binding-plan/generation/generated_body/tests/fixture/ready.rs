use super::*;
pub(in crate::semantic::target_binding_plan) fn run<T>(
    f: &Fixture,
    probe: &dyn RenderControlProbeV1,
    interval: u32,
    run: impl FnOnce(
        PreparedTargetBindingV1<'_>,
        PreparedTargetTypesV1,
        GeneratedBodyAdmissionV1<'_>,
        &mut SourceTargetWorkV1<'_, '_>,
    ) -> T,
) -> T {
    let array = base::symbol("Array");
    let result = base::symbol("Result");
    let size_error = base::symbol("SizeError");
    struct Empty;
    impl TargetArtifactBytesV1 for Empty {
        fn get(&self, _: &str) -> Option<&[u8]> {
            None
        }
    }
    let facts = TargetBindingPreInputsV1 {
        contract: &f.plan.contract,
        binding: &f.projection.binding,
        library: &f.plan.library,
        bundle_content: &f.plan.bundle_content,
        builtins: &[],
        constructors: &[],
        native_events: &[],
        index: &[],
        catalogue_leaves: &[],
        grammar_leaves: &[],
        resources: &[],
        operations: &[],
        declarations: &[],
        types: &[],
        scalars: &[],
        array: &array,
        result: &result,
        size_error: &size_error,
        name_limits: BindingNameLimitsV1 {
            token: 100_000,
            qualified: 200_000,
            path: 1_000_000,
        },
        package: &f.package,
        helpers: &f.request.helper_contracts,
        finite_helpers: &[],
        occupied: &[],
        dependency_artifacts: &Empty,
    };
    let structural = TargetRenderOptionsV1 {
        package: f.package.clone(),
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let resource_inputs = TargetResourceInputsV1 {
        declarations: f.projection.declarations.clone(),
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: f.request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = TargetBindingPreContextV1 {
        internal_hasher: None,
        request: &f.request,
        structural: &structural,
        binding: &f.projection.binding,
        resource_inputs: &resource_inputs,
        validation: &validation,
        facts: &facts,
        artifact_path: "binding.json",
    };
    let control = SourceRenderControlV1 {
        probe,
        max_work_between_polls: interval,
    };
    let mut owner = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
    let prepared = prepare_target_binding_plan_with_work_v1(&f.plan, &context, &mut owner).unwrap();
    let mut types = f.types.clone();
    types
        .rendered
        .files
        .push(prepared.plan_artifact_with_work_v1(&mut owner).unwrap());
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &f.projection.binding,
        resource_inputs: &resource_inputs,
    };
    let assembly = prepare_target_types_with_work_v1(
        &f.request,
        &types,
        &f.projection,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let entry = GeneratedBodyEntryV1::TypeOperation {
        type_id: TypeId(17),
        role: ValueOperationRoleV1::Make,
        member: None,
    };
    let expected_signature = GeneratedBodySignatureV1::TypeOperation(&f.expected_signature);
    let actual_signature =
        GeneratedBodySignatureV1::TypeOperation(&f.types.api.operations[0].signature);
    let expected_representation = [GeneratedBodyRepresentationInputV1 {
        value: GeneratedBodyValueV1::TypeReturn {
            r#type: &f.expected_signature.returns,
            ownership: ReturnOwnership::Value,
        },
        revision: &f.representation_revision,
        binding: &f.representation,
    }];
    let actual_representation = [GeneratedBodyRepresentationInputV1 {
        value: GeneratedBodyValueV1::TypeReturn {
            r#type: &f.types.api.operations[0].signature.returns,
            ownership: ReturnOwnership::Value,
        },
        revision: &f.representation_revision,
        binding: &f.representation,
    }];
    let expected_wrapper = GeneratedBodyAdapterInputV1 {
        binding: &f.wrapper,
        signature: expected_signature,
        representations: &expected_representation,
    };
    let actual_wrapper = GeneratedBodyAdapterInputV1 {
        binding: &f.wrapper,
        signature: actual_signature,
        representations: &actual_representation,
    };
    let expected_helpers = [GeneratedBodyAdapterInputV1 {
        binding: &f.helper,
        signature: expected_signature,
        representations: &expected_representation,
    }];
    let actual_helpers = [GeneratedBodyAdapterInputV1 {
        binding: &f.helper,
        signature: actual_signature,
        representations: &actual_representation,
    }];
    let expected_member = vec!["entries".into(), "makeBool".into(), "compiler".into()];
    let actual_member = vec!["entries".into(), "makeBool".into(), "compiler".into()];
    let definitions = [GeneratedBodyDefinitionV1 {
        entry,
        signature: expected_signature,
        factory: &f.expected_factory,
        implementation: &f.expected_implementation,
        member_path: &expected_member,
        wrapper: expected_wrapper,
        helpers: &expected_helpers,
        control: None,
        origin: OriginId(1),
    }];
    let emissions = [GeneratedBodyEmissionV1 {
        private_hash: None,
        entry,
        signature: actual_signature,
        factory: &f.factory,
        implementation: &f.implementation,
        member_path: &actual_member,
        wrapper: actual_wrapper,
        helpers: &actual_helpers,
        control: None,
    }];
    let capability = GeneratedFactoryLinkCapabilityV1 {
        contract: f.body_contract.clone(),
    };
    let profile = GeneratedBodyProfileV1 {
        profile: &f.package.profile,
        contract: &f.body_contract,
        mode: GeneratedBodyProfileModeV1::ExecutableFactory,
        factory_link: Some(&capability),
    };
    let factories = [GeneratedBodyFactoryInputV1 {
        private_hash_calls: &[],
        export: &f.expected_factory,
        signature_contract: &f.body_contract,
        declaration: &f.factory,
    }];
    let entries = [GeneratedBodyEntryLinkInputV1 {
        private_hash: None,
        entry,
        signature: actual_signature,
        implementation: &f.implementation,
        member_path: &actual_member,
        wrapper: actual_wrapper,
        helpers: &actual_helpers,
        control: None,
    }];
    let links = [GeneratedBodyLinkInputV1 {
        binding: &f.projection.binding,
        profile: &f.package.profile,
        contract: &f.body_contract,
        capability: &capability,
        factory: &f.factory,
        entries: &entries,
    }];
    let wrappers = [expected_wrapper];
    let admission = GeneratedBodyAdmissionV1 {
        profile: &profile,
        factories: &factories,
        definitions: &definitions,
        emissions: &emissions,
        links: &links,
        wrappers: &wrappers,
        helpers: &expected_helpers,
        representations: &expected_representation,
        contracts: &f.contracts,
    };
    run(prepared, assembly, admission, &mut owner)
}
