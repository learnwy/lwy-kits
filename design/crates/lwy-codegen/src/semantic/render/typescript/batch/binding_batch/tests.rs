//! Actual bytes/spans and signatures are checked together across the S4 boundary.
use super::super::super::role_text::{RuntimeNames, TypeName};
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render_control::*;
use crate::semantic::{
    graph::*, target_binding_plan::*, target_resource::SourceTargetWorkV1, target_types::*,
};
fn placement(role: BindingRoleKindV1, name: &str) -> BindingRoleV1 {
    BindingRoleV1 {
        role,
        target: TargetSymbol {
            package: package(),
            module: vec!["fixture".into()],
            name: name.into(),
            kind: TargetSymbolKindV1::Function,
        },
        abi: BoundaryAbi::LanguageModule {
            contract: revision("language"),
        },
        // Deliberately unrelated candidate signature: emission must derive the
        // actual one from the operation facts, not copy this expected record.
        signature: BindingEntrySignatureV1 {
            context: BindingEntryContextV1::Call,
            parameters: vec![],
            returns: BindingReturnV1::FrameAction,
        },
    }
}
#[test]
fn emitted_leaf_span_and_actual_signature_share_the_independent_source_ir() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 10_000_000;
    request.limits.artifact_bytes = 100_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let signature = signature();
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(frame()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    let source = TargetTypeRefV1::Graph(TypeId(2));
    let result = TargetTypeRefV1::Graph(TypeId(3));
    let parameters = [TargetParameterV1 {
        r#type: source.clone(),
        ownership: Ownership::Borrow,
    }];
    let operation = BindingOperationInputV1 {
        leaf: "synthetic/leaf",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::Public,
        parameters: &parameters,
        result: &result,
        control: None,
        requirements: &[],
        runtime_required: false,
        accepts_callable: false,
    };
    let types = [
        TypeName {
            reference: &source,
            local: "Input",
        },
        TypeName {
            reference: &result,
            local: "Output",
        },
    ];
    let placements = [placement(BindingRoleKindV1::Call, "callLeaf")];
    let runtime = RuntimeNames {
        context: "Context",
        call: "Call",
        action: "FrameAction",
        cleanup: "CleanupStep",
    };
    let path = "fixture.d.ts".to_owned();
    let batch = emit(
        &BindingBatchInput {
            operation: &operation,
            convention: TargetConventionV1::Leaf,
            placements: &placements,
            origin: OriginId(8),
            path: &path,
            types: &types,
            runtime: &runtime,
            frame: None,
            imports: &[],
        },
        &mut owner,
    )
    .unwrap();
    let records = batch.records(&mut owner).unwrap();
    let record = &records[0];
    let BindingArtifactDeclarationV1::Role(actual) = record.declaration else {
        panic!("actual role");
    };
    assert!(
        matches!(&actual.signature.parameters[0],BindingParameterV1::Source {r#type,ownership:Ownership::Borrow} if r#type==&source)
    );
    assert!(
        matches!(&actual.signature.returns,BindingReturnV1::Call {result:r,ownership:ReturnOwnership::Value} if r==&result)
    );
    let bytes =
        &batch.file.bytes[record.declaration_start as usize..record.declaration_end as usize];
    assert_eq!(
        std::str::from_utf8(bytes).unwrap(),
        "export declare function callLeaf(c:Context,p0:Input):Call<Output>;\n"
    );
    assert_eq!(record.origin, OriginId(8));
    assert_eq!(record.symbol.artifact, batch.file.path);
    assert_eq!(record.symbol.name, actual.target.name);
    assert_eq!(batch.file.content, owner.digest(&batch.file.bytes).unwrap());
}
#[test]
fn callback_family_has_typed_request_return_and_all_four_role_spans() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 10_000_000;
    request.limits.artifact_bytes = 100_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let signature = signature();
    let frame = frame();
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(frame.clone()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    let source = TargetTypeRefV1::Graph(TypeId(2));
    let result = TargetTypeRefV1::Graph(TypeId(3));
    let callable = TargetTypeRefV1::Graph(TypeId(4));
    let parameters = vec![TargetParameterV1 {
        r#type: source.clone(),
        ownership: Ownership::Value,
    }];
    let control_plan = BindingControlPlanV1 {
        frame,
        channels: vec![BindingChannelV1 {
            index: 0,
            origin: OriginId(1),
            payload: BindingChannelPayloadV1::SourceCallback {
                signature: signature.clone(),
                parameters: parameters.clone(),
                result: result.clone(),
                return_ownership: ReturnOwnership::Value,
                callable_type: callable.clone(),
            },
        }],
        types: [
            (ControlTypeRoleV1::HelperFrame, "HelperFrame"),
            (ControlTypeRoleV1::CallbackRequest, "CallbackRequest"),
            (ControlTypeRoleV1::CallbackReturn, "CallbackReturn"),
            (ControlTypeRoleV1::CancellationAck, "Acknowledgement"),
        ]
        .into_iter()
        .map(|(role, name)| ControlTypeSymbolV1 {
            role,
            target: ControlTypeTargetV1 {
                package: package(),
                module: vec!["fixture".into()],
                name: name.into(),
            },
        })
        .collect(),
    };
    let operation = BindingOperationInputV1 {
        leaf: "synthetic/callback",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::Public,
        parameters: &parameters,
        result: &result,
        control: Some(&control_plan),
        requirements: &[],
        runtime_required: false,
        accepts_callable: true,
    };
    let types = [
        TypeName {
            reference: &source,
            local: "Input",
        },
        TypeName {
            reference: &result,
            local: "Output",
        },
        TypeName {
            reference: &callable,
            local: "Callable",
        },
    ];
    let placements = [
        placement(BindingRoleKindV1::Begin, "begin"),
        placement(BindingRoleKindV1::Resume, "resume"),
        placement(BindingRoleKindV1::Cancel, "cancel"),
        placement(BindingRoleKindV1::Ack, "acknowledge"),
    ];
    let runtime = RuntimeNames {
        context: "Context",
        call: "Call",
        action: "FrameAction",
        cleanup: "CleanupStep",
    };
    let path = "callback.d.ts".to_owned();
    let batch = emit(
        &BindingBatchInput {
            operation: &operation,
            convention: TargetConventionV1::CallbackFrame,
            placements: &placements,
            origin: OriginId(8),
            path: &path,
            types: &types,
            runtime: &runtime,
            frame: Some("ConcreteFrame"),
            imports: &[],
        },
        &mut owner,
    )
    .unwrap();
    let records = batch.records(&mut owner).unwrap();
    for role in [
        BindingRoleKindV1::Begin,
        BindingRoleKindV1::Resume,
        BindingRoleKindV1::Cancel,
        BindingRoleKindV1::Ack,
    ] {
        assert!(records.iter().any(|r| matches!(r.declaration,BindingArtifactDeclarationV1::Role(actual) if actual.role==role)));
    }
    let request = records
        .iter()
        .find(|r| {
            matches!(
                r.declaration,
                BindingArtifactDeclarationV1::Control {
                    role: ControlTypeRoleV1::CallbackRequest,
                    ..
                }
            )
        })
        .unwrap();
    let text = std::str::from_utf8(
        &batch.file.bytes[request.declaration_start as usize..request.declaration_end as usize],
    )
    .unwrap();
    assert!(
        text.contains("channel:0;readonly callable:Callable;readonly arguments:readonly [Input]")
    );
    let returned = records
        .iter()
        .find(|r| {
            matches!(
                r.declaration,
                BindingArtifactDeclarationV1::Control {
                    role: ControlTypeRoleV1::CallbackReturn,
                    ..
                }
            )
        })
        .unwrap();
    let text = std::str::from_utf8(
        &batch.file.bytes[returned.declaration_start as usize..returned.declaration_end as usize],
    )
    .unwrap();
    assert!(text.contains("readonly value:Call<Output>"));
    let BindingArtifactDeclarationV1::Control { plan, .. } = request.declaration else {
        unreachable!()
    };
    assert!(
        matches!(&plan.channels[0].payload,BindingChannelPayloadV1::SourceCallback {callable_type,..} if callable_type==&callable)
    );
    assert!(
        records
            .windows(2)
            .all(|pair| pair[0].declaration_end <= pair[1].declaration_start)
    );
}
