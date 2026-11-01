//! Synthetic H proves safe typed emission; the genuine private engine join remains absent.
use super::*;
use crate::semantic::render::typescript::{
    family_source::*, native_members::*, native_types::*, role_text::*, tokens::Tokens,
};
mod fixture;

#[test]
fn hash_typed_emission_preserves_both_borrows_and_separate_early_revision() {
    fixture::run(|request, options, validation| {
        struct Continue;
        impl RenderControlProbeV1 for Continue {
            fn poll(&self) -> RenderControlStateV1 {
                RenderControlStateV1::Continue
            }
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        let context = TargetBindingPreContextV1 {
            request,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            internal_hasher: options.bound.internal_hasher,
            validation,
            facts: options.bound.binding_input.facts,
            artifact_path: options.bound.binding_input.artifact_path,
        };
        let prepared = prepare_target_binding_plan_with_work_v1(
            options.bound.binding_input.plan,
            &context,
            &mut owner,
        )
        .unwrap();
        prepared
            .validate_generated_pre_inputs_with_work_v1(options.body, &mut owner)
            .unwrap();
        let selected = prepared.read_with_work(&mut owner).unwrap();
        let inputs = NativeMemberInputs {
            request,
            view: selected.types,
            options: context.structural,
            support: &context.resource_inputs.support_types,
            types: context.facts.types,
            scalars: context.facts.scalars,
            builtins: context.facts.builtins,
        };
        let plan = derive_hash(inputs, TypeId(17), None, &mut owner).unwrap();
        let GeneratedBodySignatureV1::TypeOperation(expected) =
            options.body.definitions[0].signature
        else {
            panic!("Hash signature")
        };
        assert_eq!(plan.signature.read(), expected);
        let NativeRecipe::Hash {
            representation_contract,
            issuer,
            ..
        } = plan.recipe
        else {
            panic!("Hash recipe")
        };
        assert_ne!(representation_contract, &issuer.contract);
        assert_eq!(issuer.target.name, "internalHasher");
        check_representations(&plan, options.body.wrappers[0], &mut owner).unwrap();
        let signature = plan.signature.read();
        let types = [
            TypeName {
                reference: &signature.parameters[0].r#type,
                local: "Receiver",
            },
            TypeName {
                reference: &signature.parameters[1].r#type,
                local: "Hasher",
            },
            TypeName {
                reference: &signature.returns,
                local: "Unit",
            },
        ];
        let ir = crate::semantic::render::typescript::representation::type_ir(
            selected.types,
            &mut owner,
        )
        .unwrap();
        let native = [NativeType {
            source: &ir[0],
            name: "Receiver",
            binding: "boolBinding",
            wrapper: "BoolWrapper",
        }];
        let families = FamilyInput {
            types: &native,
            support: &[],
            namespaces: NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            representations_name: "Representations",
        };
        let role =
            crate::semantic::render::typescript::role_ir::type_operation_ir(signature, &mut owner)
                .unwrap();
        let names = RuntimeNames {
            context: "CallContextV1",
            call: "Call",
            cleanup: "CleanupStep",
            action: "FrameAction",
        };
        let mut tokens = Tokens::new();
        tokens.syntax("import type * as Runtime from \"@learnwy/app-core/runtime\";import * as Values from \"@learnwy/app-core/values\";type Receiver=boolean;type Hasher=Runtime.InternalHasherV1;type Unit=Values.Unit;type CallContextV1=Runtime.CallContextV1;type Call<T>=Values.Call<T>;type CleanupStep=never;type FrameAction=never;function build(binder:Runtime.GeneratedModuleBinderV1,boolBinding:{value:Runtime.ValueRepresentationV1<boolean>},scope:Runtime.LeafBodyScopeV1){const selectedHelper=",&mut owner).unwrap();
        crate::semantic::render::typescript::factory_source::hash_tokens(
            &mut tokens,
            TypeId(17),
            &families,
            &mut owner,
        )
        .unwrap();
        tokens.syntax(";if(selectedHelper.kind===\"err\")return selectedHelper;const selected=scope.use(selectedHelper.value);if(selected.kind===\"err\")return selected;const invoke=selected.value;",&mut owner).unwrap();
        for token in void_unit_tokens(
            "hashBoolBody",
            "invoke",
            "Values",
            &role,
            &types,
            &names,
            &mut owner,
        )
        .unwrap()
        {
            tokens.push(token, &mut owner).unwrap();
        }
        tokens
            .syntax("return Values.ok(hashBoolBody);}", &mut owner)
            .unwrap();
        let tokens = tokens.finish();
        let text=crate::semantic::render::typescript::text::emit_typescript_declaration_text_with_work_v1(&[crate::semantic::render::typescript::text::TypeScriptDeclarationV1 {tokens:&tokens,origin:OriginId(1)}],&mut owner).unwrap();
        let source = std::str::from_utf8(&text.bytes).unwrap();
        assert!(source.contains("invoke(c,p0,p1)"));
        assert!(source.contains("Values.UNIT"));
        assert!(source.contains("protocol.value.hashContribution()"));
        assert!(!source.contains("binder.leaf"));
        if let Some(destination) = std::env::var_os("LWY_TASK55_EMIT_HASH_PATH") {
            let path = std::path::PathBuf::from(destination);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("hash-body.ts"), &text.bytes).unwrap();
        }
        // A later, consistently supplied issuer contract cannot replace the
        // separately retained early representation revision.
        let mut positions = options.body.wrappers[0].representations.to_vec();
        positions[1].revision = &issuer.contract;
        let changed = GeneratedBodyAdapterInputV1 {
            representations: &positions,
            ..options.body.wrappers[0]
        };
        let error = check_representations(&plan, changed, &mut owner)
            .err()
            .unwrap();
        assert!(matches!(
            error,
            SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                issue: ValidationIssue::Symbol,
                ..
            })
        ));
    });
}

#[test]
fn hash_typed_plan_requires_the_early_non_value_relation() {
    fixture::run(|request, options, validation| {
        struct Continue;
        impl RenderControlProbeV1 for Continue {
            fn poll(&self) -> RenderControlStateV1 {
                RenderControlStateV1::Continue
            }
        }
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        let context = TargetBindingPreContextV1 {
            request,
            structural: options.bound.structural,
            binding: options.bound.binding,
            resource_inputs: options.bound.resource_inputs,
            internal_hasher: None,
            validation,
            facts: options.bound.binding_input.facts,
            artifact_path: options.bound.binding_input.artifact_path,
        };
        let prepared = prepare_target_binding_plan_with_work_v1(
            options.bound.binding_input.plan,
            &context,
            &mut owner,
        )
        .unwrap();
        let selected = prepared.read_with_work(&mut owner).unwrap();
        let inputs = NativeMemberInputs {
            request,
            view: selected.types,
            options: context.structural,
            support: &context.resource_inputs.support_types,
            types: context.facts.types,
            scalars: context.facts.scalars,
            builtins: context.facts.builtins,
        };
        let error = derive_hash(inputs, TypeId(17), None, &mut owner)
            .err()
            .unwrap();
        assert!(matches!(
            error,
            SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                issue: ValidationIssue::Symbol,
                ..
            })
        ));
    });
}
