use super::*;
impl SyntaxFixture {
    pub fn with_inputs<T>(&self, run: impl FnOnce(&TargetBindingInputsV1<'_>) -> T) -> T {
        let artifact =
            target_type_resource_v1(&self.request, &self.types, &self.projection).unwrap();
        let resource_ref = reference(&artifact);
        let bundle = crate::baseline::Bundle(self.types.rendered.files.clone());
        let resource = read_target_type_resource_v1(
            &artifact.bytes,
            &TargetResourceAdmissionV1 {
                expected_binding: self.projection.binding.clone(),
                resource: resource_ref.clone(),
                limits: self.request.limits.clone(),
            },
            &bundle,
        )
        .unwrap();
        let instance = &self.plan.instances[0];
        let row = &self.plan.index[0];
        let leaves = vec![row.leaf.clone()];
        let builtins = [BindingBuiltinInputV1 {
            leaf: &row.leaf,
            source: &row.source,
            category: BindingBuiltinCategoryV1::Syntax,
            static_only: true,
            signature: None,
            semantics: &row.semantics,
            requirements: &[],
        }];
        let parameters = instance
            .normalized_signature
            .parameters
            .iter()
            .map(|p| TargetParameterV1 {
                r#type: self
                    .maps
                    .iter()
                    .find(|(ty, _)| *ty == p.ty)
                    .unwrap()
                    .1
                    .clone(),
                ownership: p.ownership,
            })
            .collect::<Vec<_>>();
        let result = self
            .maps
            .iter()
            .find(|(ty, _)| *ty == instance.normalized_signature.returns)
            .unwrap()
            .1
            .clone();
        let operations = [BindingOperationInputV1 {
            leaf: &instance.leaf,
            key: &instance.key,
            signature: &instance.normalized_signature,
            visibility: instance.visibility,
            parameters: &parameters,
            result: &result,
            control: None,
            requirements: &[],
            runtime_required: false,
            accepts_callable: false,
        }];
        let types = self
            .maps
            .iter()
            .map(|(source, target)| BindingTypeInputV1 { source, target })
            .collect::<Vec<_>>();
        let scalars = self
            .scalars
            .iter()
            .map(|(kind, declaration)| BindingScalarInputV1 {
                kind: *kind,
                declaration,
            })
            .collect::<Vec<_>>();
        let constructors = self
            .constructors
            .iter()
            .map(|(kind, declaration)| BindingConstructorInputV1 {
                kind: *kind,
                declaration,
            })
            .collect::<Vec<_>>();
        let finite = [BindingFiniteHelperInputV1 {
            body: &self.body,
            path: "finite-helper.json",
            package: &self.package.package,
            dependencies: &self.dependencies,
        }];
        let actual = EmittedSymbol {
            module: instance.roles[0].target.module.clone(),
            name: instance.roles[0].target.name.clone(),
            artifact: self.types.rendered.files[0].path.clone(),
        };
        let emitted = [BindingArtifactInputV1 {
            package: &instance.roles[0].target.package,
            declaration: BindingArtifactDeclarationV1::Role(&instance.roles[0]),
            symbol: &actual,
            declaration_start: self.span,
            declaration_end: self.types.rendered.files[0].bytes.len() as u64,
            origin: OriginId(1),
        }];
        let array = symbol("Array", DeclarationKind::BuiltinType);
        let result_symbol = symbol("Result", DeclarationKind::Union);
        let size_error = symbol("SizeError", DeclarationKind::Enum);
        run(&TargetBindingInputsV1 {
            contract: &self.plan.contract,
            binding: &self.plan.binding,
            library: &self.plan.library,
            bundle_content: &self.plan.bundle_content,
            builtins: &builtins,
            constructors: &constructors,
            native_events: &[],
            index: &self.plan.index,
            catalogue_leaves: &leaves,
            grammar_leaves: &leaves,
            resources: &self.resources,
            operations: &operations,
            declarations: &[],
            types: &types,
            scalars: &scalars,
            array: &array,
            result: &result_symbol,
            size_error: &size_error,
            name_limits: BindingNameLimitsV1 {
                token: 100_000,
                qualified: 200_000,
                path: 1_000_000,
            },
            package: &self.package,
            helpers: &self.request.helper_contracts,
            finite_helpers: &finite,
            resource: &resource,
            resource_artifact: &resource_ref,
            artifacts: &bundle,
            declarations_in_artifacts: &emitted,
            occupied: &[],
        })
    }
}
