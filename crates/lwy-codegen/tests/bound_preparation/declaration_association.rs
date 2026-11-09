//! Structural H cases; genuine LANG source production is exercised by its owner.
use super::super::*;
use lwy_codegen::semantic::{graph::*, request::*, target_types::*};
fn law() -> Revision {
    Revision {
        component: "lwy.app.target-declaration-association".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("9c640c3f7aea61476dbb4d9a6174b5961eb3ee34aa87d80006c0d9c99e9c0367".into()),
    }
}
fn with_association(
    run: impl FnOnce(&TargetBindingPlanV1, &TargetBindingPreContextV1<'_>, &SourceRenderControlV1<'_>),
) {
    super::callable_kinds::fixture::with_case(
        TargetSymbolKindV1::Function,
        |old, old_context, _| {
            let mut request = old_context.request.clone();
            let mut public = symbol("wrapper", DeclarationKind::Method);
            public.occurrence = Some(7);
            let OperationIdentityV1::Declaration(intrinsic) = &old.instances[0].key.operation
            else {
                panic!("declaration");
            };
            let mut location = request.origins.entries[0].clone();
            location.id = OriginId(2);
            location.symbol = Some(public.clone());
            location.source.as_mut().unwrap().range = ByteRange { start: 10, end: 11 };
            request.origins.entries[0].symbol = Some(intrinsic.clone());
            request.origins.entries.push(location.clone());
            location.id = OriginId(3);
            location.source.as_mut().unwrap().range = ByteRange { start: 12, end: 20 };
            request.origins.entries.push(location.clone());
            location.id = OriginId(4);
            location.source.as_mut().unwrap().range = ByteRange { start: 13, end: 16 };
            request.origins.entries.push(location.clone());
            location.id = OriginId(5);
            location.symbol = Some(intrinsic.clone());
            location.source.as_mut().unwrap().range = ByteRange { start: 0, end: 1 };
            request.origins.entries.push(location);
            let SignatureBasisV1::DeclarationSignature(signature) =
                &old.instances[0].signature_basis
            else {
                panic!("template");
            };
            let template = |symbol: &RenderSymbolId, declaration_origin, body_origin| {
                BindingSourceTemplateV1 {
                    declaration: symbol.clone(),
                    signature: signature.clone(),
                    formal_order: vec![],
                    type_arguments: vec![],
                    length_arguments: vec![],
                    profile_arguments: vec![],
                    self_type: None,
                    member: None,
                    visibility: TargetVisibilityV1::Public,
                    definition: BindingSourceDefinitionV1 {
                        declaration: symbol.clone(),
                        declaration_origin,
                        body_origin,
                    },
                }
            };
            let mut p = template(&public, OriginId(2), Some(OriginId(3)));
            p.self_type = Some(ty("Bool"));
            p.member = Some(BindingSourceMemberV1 {
                owner: symbol("Bool", DeclarationKind::BuiltinType),
                member: public.clone(),
            });
            let i = template(intrinsic, OriginId(1), None);
            let edge = BindingCheckedCallEdgeV1 {
                caller: p.definition.clone(),
                callee: intrinsic.clone(),
                call_origin: OriginId(4),
                callee_arguments: vec![],
                callee_signature: signature.clone(),
                member: None,
            };
            let relation = BindingImplementationAssociationV1 {
                implementation: i,
                intrinsic_origin: OriginId(5),
                semantics: request.graph.semantics.clone(),
                requirements: old_context.facts.builtins[0].requirements.to_vec(),
                paths: vec![vec![edge]],
            };
            let expected = [LeafDispositionV1 {
                leaf: old_context.facts.index[0].leaf.clone(),
                source: BuiltinSourceRef::Symbol(public.clone()),
                semantics: request.graph.semantics.clone(),
                disposition: LeafDispositionKindV1::AssociatedDeclarationTemplate {
                    association_contract: law(),
                    public: p,
                    finite: None,
                    implementations: vec![relation],
                },
                requirements: old_context.facts.builtins[0].requirements.to_vec(),
                origin: OriginId(2),
            }];
            let builtins = [BindingBuiltinInputV1 {
                source: &expected[0].source,
                ..old_context.facts.builtins[0]
            }];
            let resources = [SourceResourceRefV1 {
                path: "contracts/target-declaration-association-v1.md".into(),
                content: law().content,
            }];
            let facts = TargetBindingPreInputsV1 {
                index: &expected,
                builtins: &builtins,
                resources: &resources,
                ..*old_context.facts
            };
            let mut candidate = old.clone();
            candidate.index = expected.to_vec();
            candidate.minor = 1;
            let mut resource_inputs = old_context.resource_inputs.clone();
            resource_inputs.declarations.push(DeclarationBindingV1 {
                symbol: public,
                origin: OriginId(2),
                body: DeclarationBodyV1::Callable {
                    signature: signature.clone(),
                },
            });
            let context = TargetBindingPreContextV1 {
                request: &request,
                facts: &facts,
                resource_inputs: &resource_inputs,
                ..*old_context
            };
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            run(&candidate, &context, &control);
        },
    );
}
#[test]
fn checked_association_preserves_distinct_ids_and_public_preparation_and_wire() {
    with_association(|candidate, context, control| {
        let mut owner = SourceTargetWorkV1::new(context.request, control, None).unwrap();
        let prepared =
            prepare_target_binding_plan_with_work_v1(candidate, context, &mut owner).unwrap();
        let read = prepared.read_with_work(&mut owner).unwrap();
        assert_eq!(read.plan.minor, 1);
        let LeafDispositionKindV1::AssociatedDeclarationTemplate {
            public,
            implementations,
            ..
        } = &read.plan.index[0].disposition
        else {
            panic!("association lost");
        };
        assert_ne!(
            public.declaration,
            implementations[0].implementation.declaration
        );
        assert_eq!(
            read.plan.instances[0].key.operation,
            OperationIdentityV1::Declaration(implementations[0].implementation.declaration.clone())
        );
        let artifact = prepared.plan_artifact_with_work_v1(&mut owner).unwrap();
        assert!(
            std::str::from_utf8(&artifact.bytes)
                .unwrap()
                .contains("associated_declaration_template")
        );
    });
}
#[test]
fn checked_association_rejects_mutated_identity_path_self_formals_effects_and_origin_against_originals()
 {
    with_association(|candidate, context, control| {
        for mutation in 0..9 {
            let mut altered = candidate.clone();
            let LeafDispositionKindV1::AssociatedDeclarationTemplate {
                public,
                implementations,
                ..
            } = &mut altered.index[0].disposition
            else {
                panic!("association");
            };
            match mutation {
                0 => {
                    implementations[0]
                        .implementation
                        .declaration
                        .module
                        .package
                        .source = digest(b"foreign")
                }
                1 => implementations[0].paths.clear(),
                2 => implementations[0].paths[0][0].caller.body_origin = Some(OriginId(1)),
                3 => implementations[0].implementation.self_type = Some(ty("Bool")),
                4 => implementations[0]
                    .implementation
                    .formal_order
                    .push(BindingArgumentKindV1::Length),
                5 => {
                    implementations[0].paths[0][0].callee_signature.call_mode = DeclCallMode::Async
                }
                6 => public.definition.declaration_origin = OriginId(99),
                7 => {
                    implementations[0].paths[0][0].member = Some(BindingSourceMemberV1 {
                        owner: public.declaration.clone(),
                        member: public.declaration.clone(),
                    })
                }
                _ => implementations[0].implementation.declaration.occurrence = Some(99),
            }
            let mut owner = SourceTargetWorkV1::new(context.request, control, None).unwrap();
            assert!(
                prepare_target_binding_plan_with_work_v1(&altered, context, &mut owner).is_err(),
                "mutation {mutation}"
            );
        }
        let no_resource = TargetBindingPreInputsV1 {
            resources: &[],
            ..*context.facts
        };
        let missing = TargetBindingPreContextV1 {
            facts: &no_resource,
            ..*context
        };
        let mut owner = SourceTargetWorkV1::new(context.request, control, None).unwrap();
        assert!(prepare_target_binding_plan_with_work_v1(candidate, &missing, &mut owner).is_err());
    });
}
#[test]
fn checked_association_minor_selection_rejects_both_mismatches() {
    with_association(|candidate, context, control| {
        let mut mismatch = candidate.clone();
        mismatch.minor = 0;
        let mut owner = SourceTargetWorkV1::new(context.request, control, None).unwrap();
        assert!(prepare_target_binding_plan_with_work_v1(&mismatch, context, &mut owner).is_err());
    });
    super::callable_kinds::fixture::with_case(
        TargetSymbolKindV1::Function,
        |candidate, context, owner| {
            let mut mismatch = candidate.clone();
            mismatch.minor = 1;
            assert!(prepare_target_binding_plan_with_work_v1(&mismatch, context, owner).is_err());
        },
    );
}
