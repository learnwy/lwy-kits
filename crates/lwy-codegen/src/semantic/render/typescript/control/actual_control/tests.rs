//! Reconstructed output facts must retain callbacks and real native associations.
use crate::semantic::render::typescript::support::test_support::*;
use super::*;
use crate::semantic::render_control::*;
fn target() -> ControlTypeTargetV1 {
    ControlTypeTargetV1 {
        package: package(),
        module: vec!["fixture".into()],
        name: "Control".into(),
    }
}
fn callback<'a>(
    signature: &'a DeclSignature,
    result: &'a TargetTypeRefV1,
    callable: &'a TargetTypeRefV1,
    parameters: &'a [TargetParameterV1],
) -> CallbackCase<'a> {
    CallbackCase {
        index: 0,
        origin: OriginId(1),
        signature,
        parameters,
        result,
        ownership: ReturnOwnership::Owned,
        callable,
    }
}
#[test]
fn actual_control_preserves_callback_ownership_and_native_protocol_identity() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 5_000_000;
    request.limits.artifact_bytes = 100_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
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
    let result = TargetTypeRefV1::Graph(TypeId(80));
    let callable = TargetTypeRefV1::Library {
        declaration: frame.clone(),
        arguments: vec![result.clone()],
    };
    let parameters = [TargetParameterV1 {
        r#type: TargetTypeRefV1::Graph(TypeId(30)),
        ownership: Ownership::Borrow,
    }];
    let target = target();
    let contract = revision("native-protocol");
    let family = ControlFamily {
        key: &key,
        frame: &frame,
        declarations: vec![
            ControlDeclaration {
                target: &target,
                body: ControlBody::CallbackRequest(vec![callback(
                    &signature,
                    &result,
                    &callable,
                    &parameters,
                )]),
            },
            ControlDeclaration {
                target: &target,
                body: ControlBody::CallbackReturn(vec![callback(
                    &signature,
                    &result,
                    &callable,
                    &parameters,
                )]),
            },
            ControlDeclaration {
                target: &target,
                body: ControlBody::ResumeEvent(vec![
                    EventCase::Callback(callback(&signature, &result, &callable, &parameters)),
                    EventCase::Native {
                        index: 1,
                        origin: OriginId(2),
                        contract: &contract,
                        protocol: "real.port",
                        completion: "finish",
                        disposal: "dispose",
                    },
                ]),
            },
            ControlDeclaration {
                target: &target,
                body: ControlBody::Activation {
                    result: &result,
                    ownership: ReturnOwnership::Owned,
                },
            },
            ControlDeclaration {
                target: &target,
                body: ControlBody::CompletionSlot {
                    result: &result,
                    ownership: ReturnOwnership::Owned,
                },
            },
        ],
    };
    let actual = actual_control(&family, &mut owner).unwrap();
    let plan = actual.declaration();
    let callback = &plan.channels[0];
    assert_eq!(callback.origin, OriginId(1));
    assert!(
        matches!(&callback.payload,BindingChannelPayloadV1::SourceCallback {parameters:p,result:r,return_ownership:ReturnOwnership::Owned,callable_type:c,..} if p == &parameters && r == &result && c == &callable)
    );
    assert!(
        matches!(&plan.channels[1].payload,BindingChannelPayloadV1::NativeEvent {contract:c,protocol_symbol:p,completion_member:f,disposal_member:d} if c == &contract && p == "real.port" && f == "finish" && d == "dispose")
    );
    assert_eq!(plan.frame, frame);
}
#[test]
fn divergent_emitted_callback_return_is_rejected_before_record_publication() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 5_000_000;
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
    let result = TargetTypeRefV1::Graph(TypeId(80));
    let wrong = TargetTypeRefV1::Graph(TypeId(81));
    let callable = TargetTypeRefV1::Graph(TypeId(30));
    let target = target();
    let family = ControlFamily {
        key: &key,
        frame: &frame,
        declarations: vec![
            ControlDeclaration {
                target: &target,
                body: ControlBody::CallbackRequest(vec![callback(
                    &signature,
                    &result,
                    &callable,
                    &[],
                )]),
            },
            ControlDeclaration {
                target: &target,
                body: ControlBody::CallbackReturn(vec![callback(
                    &signature,
                    &wrong,
                    &callable,
                    &[],
                )]),
            },
        ],
    };
    assert!(
        matches!(actual_control(&family,&mut owner),Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::ContractMismatch)
    );
}
