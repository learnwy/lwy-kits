//! Isolated ABI projection tests; no checked/prepared binding authority is claimed.
use super::*;
use crate::semantic::{
    graph::*, render_control::*, request::*, target_binding_plan::*, target_types::*,
};
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn frame() -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: "synthetic".into(),
                version: SemVersion {
                    major: 1,
                    minor: 0,
                    patch: 0,
                    prerelease: None,
                    build: None,
                },
                source: Digest("1".repeat(64)),
            },
            path: vec!["fixture".into()],
        },
        declaration_path: vec!["Frame".into()],
        kind: DeclarationKind::Record,
        occurrence: None,
    }
}
fn signature() -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![],
        returns: DeclType::Tuple(vec![]),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
#[test]
fn independent_source_types_drive_leaf_and_callback_abi() {
    let request = crate::semantic::render::typescript::text::tests::request();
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
    let parameters = [TargetParameterV1 {
        r#type: TargetTypeRefV1::Graph(TypeId(8)),
        ownership: Ownership::Value,
    }];
    let result = TargetTypeRefV1::Graph(TypeId(9));
    let operation = BindingOperationInputV1 {
        leaf: "synthetic/operation",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::CompilerPrivate,
        parameters: &parameters,
        result: &result,
        control: None,
        requirements: &[],
        runtime_required: false,
        accepts_callable: true,
    };
    let leaf = role_ir(&operation, TargetConventionV1::Leaf, &mut owner).unwrap();
    assert!(matches!(leaf[0].role, BindingRoleKindV1::Call));
    assert!(
        matches!(&leaf[0].parameters[0], ParameterIr::Source(p) if std::ptr::eq(*p, &parameters[0]))
    );
    assert!(
        matches!(&leaf[0].returns, ReturnIr::Call { result: r, ownership: ReturnOwnership::Value } if std::ptr::eq(*r, &result))
    );
    let callback = role_ir(&operation, TargetConventionV1::CallbackFrame, &mut owner).unwrap();
    let resume = callback
        .iter()
        .find(|r| r.role == BindingRoleKindV1::Resume)
        .unwrap();
    assert!(matches!(
        resume.parameters.as_slice(),
        [ParameterIr::HelperFrame, ParameterIr::CallbackReturn]
    ));
    assert!(
        matches!(&resume.returns, ReturnIr::HelperStep { result: r, ownership: ReturnOwnership::Value } if std::ptr::eq(*r, &result))
    );
    let ack = callback
        .iter()
        .find(|r| r.role == BindingRoleKindV1::Ack)
        .unwrap();
    assert!(matches!(
        ack.parameters.as_slice(),
        [ParameterIr::HelperFrame, ParameterIr::CancellationAck]
    ));
    assert!(matches!(ack.returns, ReturnIr::CleanupStep));
}
#[test]
fn runtime_activation_retains_exact_frame_and_source_result() {
    let request = crate::semantic::render::typescript::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let mut signature = signature();
    signature.return_ownership = ReturnOwnership::Owned;
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(frame()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    let result = TargetTypeRefV1::Graph(TypeId(19));
    let plan = BindingControlPlanV1 {
        frame: frame(),
        channels: vec![],
        types: vec![],
    };
    let mut operation = BindingOperationInputV1 {
        leaf: "synthetic/owned",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::CompilerPrivate,
        parameters: &[],
        result: &result,
        control: Some(&plan),
        requirements: &[],
        runtime_required: true,
        accepts_callable: false,
    };
    let roles = role_ir(&operation, TargetConventionV1::RuntimeIntrinsic, &mut owner).unwrap();
    let begin = roles
        .iter()
        .find(|r| r.role == BindingRoleKindV1::Begin)
        .unwrap();
    assert!(
        matches!(begin.parameters.as_slice(), [ParameterIr::Activation { frame, result: r, ownership: ReturnOwnership::Owned }] if std::ptr::eq(*frame, &plan.frame) && std::ptr::eq(*r, &result))
    );
    assert!(matches!(begin.returns, ReturnIr::FrameAction));
    let resume = roles
        .iter()
        .find(|r| r.role == BindingRoleKindV1::Resume)
        .unwrap();
    assert!(matches!(
        resume.parameters.as_slice(),
        [ParameterIr::HelperFrame, ParameterIr::ResumeEvent]
    ));
    drop(roles);

    operation.control = None;
    assert!(
        matches!(role_ir(&operation, TargetConventionV1::RuntimeIntrinsic, &mut owner), Err(SourceTypeRenderErrorV1::Rejected(e)) if e.code == crate::semantic::validate::RenderRejectCode::ContractMismatch)
    );
}
