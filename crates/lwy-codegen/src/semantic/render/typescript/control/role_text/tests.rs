//! Output-side syntax witnesses use independently written source/control names.
use super::*;
use crate::semantic::{graph::*, render_control::*, target_binding_plan::BindingRoleKindV1};
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
#[test]
fn leaf_declaration_preserves_context_source_order_and_result_type() {
    let request = crate::semantic::render::typescript::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let input = TargetTypeRefV1::Graph(TypeId(11));
    let output = TargetTypeRefV1::Graph(TypeId(22));
    let parameter = crate::semantic::target_types::TargetParameterV1 {
        r#type: input.clone(),
        ownership: Ownership::Value,
    };
    let role = RoleIr {
        role: BindingRoleKindV1::Call,
        parameters: vec![ParameterIr::Source(&parameter)],
        returns: ReturnIr::Call {
            result: &output,
            ownership: ReturnOwnership::Value,
        },
    };
    let names = [
        TypeName {
            reference: &input,
            local: "Input",
        },
        TypeName {
            reference: &output,
            local: "Output",
        },
    ];
    let runtime = RuntimeNames {
        context: "CallContextV1",
        call: "Call",
        action: "FrameAction",
        cleanup: "CleanupStep",
    };
    let tokens = declaration_tokens("operation", &role, &names, &[], &runtime, &mut owner).unwrap();
    let declarations = [TypeScriptDeclarationV1 {
        tokens: &tokens,
        origin: OriginId(1),
    }];
    let emitted = emit_typescript_declaration_text_with_work_v1(&declarations, &mut owner).unwrap();
    assert_eq!(
        std::str::from_utf8(&emitted.bytes).unwrap(),
        "export declare function operation(c:CallContextV1,p0:Input):Call<Output>;\n"
    );
}
#[test]
fn callback_resume_uses_return_capability_and_closed_invoke_request() {
    let request = crate::semantic::render::typescript::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let output = TargetTypeRefV1::Graph(TypeId(22));
    let role = RoleIr {
        role: BindingRoleKindV1::Resume,
        parameters: vec![ParameterIr::HelperFrame, ParameterIr::CallbackReturn],
        returns: ReturnIr::HelperStep {
            result: &output,
            ownership: ReturnOwnership::Value,
        },
    };
    let names = [TypeName {
        reference: &output,
        local: "Output",
    }];
    let controls = [
        ControlName {
            role: ControlTypeRoleV1::HelperFrame,
            local: "Frame",
        },
        ControlName {
            role: ControlTypeRoleV1::CallbackReturn,
            local: "Return",
        },
        ControlName {
            role: ControlTypeRoleV1::CallbackRequest,
            local: "Request",
        },
    ];
    let runtime = RuntimeNames {
        context: "CallContextV1",
        call: "Call",
        action: "FrameAction",
        cleanup: "CleanupStep",
    };
    let tokens =
        declaration_tokens("resume", &role, &names, &controls, &runtime, &mut owner).unwrap();
    let declarations = [TypeScriptDeclarationV1 {
        tokens: &tokens,
        origin: OriginId(1),
    }];
    let emitted = emit_typescript_declaration_text_with_work_v1(&declarations, &mut owner).unwrap();
    assert_eq!(
        std::str::from_utf8(&emitted.bytes).unwrap(),
        "export declare function resume(c:CallContextV1,p0:Frame,p1:Return):Call<Output>|{readonly kind:\"invoke\";readonly request:Request};\n"
    );
    assert!(matches!(
        declaration_tokens("resume", &role, &names, &[], &runtime, &mut owner),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
}

#[test]
fn void_hash_adapter_preserves_the_opaque_hasher_argument_and_halted_call() {
    let request = crate::semantic::render::typescript::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 16,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let value = TargetTypeRefV1::Graph(TypeId(1));
    let hasher = TargetTypeRefV1::Graph(TypeId(2));
    let unit = TargetTypeRefV1::Graph(TypeId(3));
    let parameters = [
        crate::semantic::target_types::TargetParameterV1 {
            r#type: value.clone(),
            ownership: Ownership::Borrow,
        },
        crate::semantic::target_types::TargetParameterV1 {
            r#type: hasher.clone(),
            ownership: Ownership::Borrow,
        },
    ];
    let role = RoleIr {
        role: BindingRoleKindV1::Call,
        parameters: parameters.iter().map(ParameterIr::Source).collect(),
        returns: ReturnIr::Call {
            result: &unit,
            ownership: ReturnOwnership::Value,
        },
    };
    let types = [
        TypeName {
            reference: &value,
            local: "Value",
        },
        TypeName {
            reference: &hasher,
            local: "InternalHasher",
        },
        TypeName {
            reference: &unit,
            local: "Unit",
        },
    ];
    let runtime = RuntimeNames {
        context: "CallContextV1",
        call: "Call",
        action: "FrameAction",
        cleanup: "CleanupStep",
    };
    let tokens = void_unit_tokens(
        "hashBody", "invoke", "Values", &role, &types, &runtime, &mut owner,
    )
    .unwrap();
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: OriginId(1),
        }],
        &mut owner,
    )
    .unwrap();
    let text = std::str::from_utf8(&text.bytes).unwrap();
    assert!(text.contains("invoke(c,p0,p1)"));
    assert!(text.contains("released.kind===\"halted\"?released:Values.completed(Values.UNIT)"));
    assert!(text.contains("p1:InternalHasher"));
}
