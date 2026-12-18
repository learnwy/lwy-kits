use super::*;
impl FrameFixture {
    pub fn with_inputs<T>(&self, run: impl FnOnce(&TargetBindingInputsV1<'_>) -> T) -> T {
        let f = &self.base;
        let artifact = target_type_resource_v1(&f.request, &f.types, &f.projection).unwrap();
        let resource_ref = crate::plan_fixture::reference(&artifact);
        let bundle = crate::baseline::Bundle(f.types.rendered.files.clone());
        let resource = read_target_type_resource_v1(
            &artifact.bytes,
            &TargetResourceAdmissionV1 {
                expected_binding: f.projection.binding.clone(),
                resource: resource_ref.clone(),
                limits: f.request.limits.clone(),
            },
            &bundle,
        )
        .unwrap();
        let instance = &f.plan.instances[0];
        let row = &f.plan.index[0];
        let leaves = vec![row.leaf.clone()];
        let builtins = [BindingBuiltinInputV1 {
            leaf: &row.leaf,
            source: &row.source,
            category: BindingBuiltinCategoryV1::Function,
            static_only: false,
            signature: Some(&instance.normalized_signature),
            semantics: &row.semantics,
            requirements: &row.requirements,
        }];
        let result = TargetTypeRefV1::Graph(TypeId(17));
        let parameter_ref = TargetTypeRefV1::Graph(TypeId(if self.stored { 19 } else { 17 }));
        let parameters = [TargetParameterV1 {
            r#type: parameter_ref.clone(),
            ownership: Ownership::Value,
        }];
        let operations = [BindingOperationInputV1 {
            leaf: &instance.leaf,
            key: &instance.key,
            signature: &instance.normalized_signature,
            visibility: instance.visibility,
            parameters: &parameters,
            result: &result,
            control: instance.control.as_ref(),
            requirements: &[],
            runtime_required: self.runtime,
            accepts_callable: false,
        }];
        let declarations = [BindingDeclarationInputV1 {
            declaration: &f.source_symbol,
            formal_order: &[],
            type_arguments: &[],
            length_arguments: &[],
            profile_arguments: &[],
            intrinsic_effects: None,
            self_type: None,
        }];
        let mut types = vec![BindingTypeInputV1 {
            source: &f.source_type,
            target: &result,
        }];
        if self.stored {
            types.push(BindingTypeInputV1 {
                source: &instance.normalized_signature.parameters[0].ty,
                target: &parameter_ref,
            });
        }
        let DeclType::Named { symbol, .. } = &f.source_type else {
            unreachable!()
        };
        let scalars = [BindingScalarInputV1 {
            kind: ScalarKind::Bool,
            declaration: symbol,
        }];
        let control = instance.control.as_ref().unwrap();
        let mut emitted = Vec::new();
        for role in &instance.roles {
            let (symbol, start, end) = self
                .spans
                .iter()
                .find(|(s, _, _)| s.name == role.target.name)
                .unwrap();
            emitted.push(BindingArtifactInputV1 {
                package: &role.target.package,
                declaration: BindingArtifactDeclarationV1::Role(role),
                symbol,
                declaration_start: *start,
                declaration_end: *end,
                origin: OriginId(1),
            });
        }
        for ty in &control.types {
            let (symbol, start, end) = self
                .spans
                .iter()
                .find(|(s, _, _)| s.name == ty.target.name)
                .unwrap();
            emitted.push(BindingArtifactInputV1 {
                package: &ty.target.package,
                declaration: BindingArtifactDeclarationV1::Control {
                    key: &instance.key,
                    role: ty.role,
                    plan: control,
                },
                symbol,
                declaration_start: *start,
                declaration_end: *end,
                origin: OriginId(1),
            });
        }
        let natives = if self.native {
            vec![BindingNativeEventInputV1 {
                event: &control.channels.last().unwrap().payload,
                resource: self.native_ref.as_ref().unwrap(),
                members: &self.native_members,
            }]
        } else {
            vec![]
        };
        let array = symbol_fn("Array");
        let result_symbol = symbol_fn("Result");
        let size_error = symbol_fn("SizeError");
        run(&TargetBindingInputsV1 {
            contract: &f.plan.contract,
            binding: &f.plan.binding,
            library: &f.plan.library,
            bundle_content: &f.plan.bundle_content,
            builtins: &builtins,
            constructors: &[],
            native_events: &natives,
            index: &f.plan.index,
            catalogue_leaves: &leaves,
            grammar_leaves: &leaves,
            resources: &[],
            operations: &operations,
            declarations: &declarations,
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
            package: &f.package,
            helpers: &f.request.helper_contracts,
            finite_helpers: &[],
            resource: &resource,
            resource_artifact: &resource_ref,
            artifacts: &bundle,
            declarations_in_artifacts: &emitted,
            occupied: &[],
        })
    }
}
fn symbol_fn(name: &str) -> RenderSymbolId {
    crate::fixture::symbol(name, DeclarationKind::BuiltinType)
}
