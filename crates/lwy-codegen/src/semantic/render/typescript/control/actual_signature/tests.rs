use crate::semantic::render::typescript::support::test_support::*;
use super::*;
use crate::semantic::{graph::*, render_control::*, target_binding_plan::BindingRoleKindV1};

#[test]
fn actual_signature_owns_its_recursive_references_after_source_ir_is_disposed() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 1_000_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let actual = {
        let mut reference = TargetTypeRefV1::Graph(TypeId(1));
        for _ in 0..8 {
            reference = TargetTypeRefV1::Library {
                declaration: frame(),
                arguments: vec![reference],
            };
        }
        let parameter = TargetParameterV1 {
            r#type: reference,
            ownership: Ownership::Borrow,
        };
        let result = TargetTypeRefV1::Graph(TypeId(2));
        let ir = RoleIr {
            role: BindingRoleKindV1::Call,
            parameters: vec![ParameterIr::Source(&parameter)],
            returns: ReturnIr::Call {
                result: &result,
                ownership: ReturnOwnership::Owned,
            },
        };
        materialize(&ir, &mut owner).unwrap()
    };
    let signature = actual.read();
    assert_eq!(signature.context, TargetContextV1::Call);
    assert_eq!(signature.convention, TargetConventionV1::Leaf);
    assert_eq!(signature.parameters[0].ownership, Ownership::Borrow);
    assert_eq!(signature.returns, TargetTypeRefV1::Graph(TypeId(2)));
    assert_eq!(signature.return_ownership, ReturnOwnership::Owned);
    let mut child = &signature.parameters[0].r#type;
    while let TargetTypeRefV1::Library { arguments, .. } = child {
        child = &arguments[0];
    }
    assert_eq!(*child, TargetTypeRefV1::Graph(TypeId(1)));
    // Disposal owns its admitted cleanup and needs no new Work allowance.
    drop(actual);
}
