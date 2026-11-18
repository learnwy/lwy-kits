//! Original frozen public ports for each actual finite operation in this H witness.
use super::*;
pub(super) fn select(
    request: &mut TypeEmissionRequest,
    runtime: &NativePackageRef,
    declarations: &[DeclSignature],
    roles: &[ValueOperationRoleV1],
    cases: &[&str],
    kind: BindingConstructorKindV1,
    tag: bool,
) -> Vec<(
    TargetHelperBindingV1,
    TargetHelperBindingV1,
    TargetHelperBindingV1,
)> {
    let selected: Vec<_> = declarations
        .iter()
        .enumerate()
        .map(|(index, signature)| {
            let role = roles[index];
            let wrapper_member = if role == ValueOperationRoleV1::Release {
                "release"
            } else {
                "leaf"
            };
            let (helper_owner, helper_member) = match role {
                ValueOperationRoleV1::Project if tag => ("GeneratedModuleBinderV1", "caseIndex"),
                ValueOperationRoleV1::Project => (
                    if kind == BindingConstructorKindV1::Result {
                        "StoredResultBindingsV1"
                    } else {
                        "AbsenceBindingsV1"
                    },
                    "project",
                ),
                ValueOperationRoleV1::Clone => ("RootBindingsV1", "clone"),
                ValueOperationRoleV1::Release => ("RootBindingsV1", "release"),
                _ if tag => ("NominalSumCaseBindingsV1", "make"),
                _ => match kind {
                    BindingConstructorKindV1::Result => ("StoredResultBindingsV1", cases[index]),
                    BindingConstructorKindV1::Outcome => ("NominalSumCaseBindingsV1", "make"),
                    _ => (
                        "AbsenceBindingsV1",
                        if index == 0 { "empty" } else { "present" },
                    ),
                },
            };
            let wrapper = contracts::selection(
                &format!("sum-wrapper-{index}"),
                "GeneratedModuleBinderV1",
                wrapper_member,
                signature,
                runtime,
                &mut request.helper_contracts,
            );
            let helper = contracts::selection(
                &format!("sum-helper-{index}"),
                helper_owner,
                helper_member,
                signature,
                runtime,
                &mut request.helper_contracts,
            );
            let representation = contracts::selection(
                &format!("sum-representation-{index}"),
                "GeneratedModuleBinderV1",
                if role == ValueOperationRoleV1::Project {
                    if tag {
                        "integer"
                    } else if kind == BindingConstructorKindV1::Result {
                        "hostResult"
                    } else {
                        "optionalResult"
                    }
                } else {
                    "declareValue"
                },
                signature,
                runtime,
                &mut request.helper_contracts,
            );
            (wrapper, helper, representation)
        })
        .collect();
    selected
}
