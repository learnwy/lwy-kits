use super::super::*;
use lwy_codegen::semantic::target_types::*;
pub(super) mod fixture;
use fixture::with_case;

fn accepts_selected_kind(kind: TargetSymbolKindV1) {
    with_case(kind, |candidate, context, owner| {
        let prepared = prepare_target_binding_plan_with_work_v1(candidate, context, owner)
            .expect("the shared allocator's selected callable category must prepare");
        let view = prepared.read_with_work(owner).unwrap();
        assert_eq!(view.plan.instances[0].selection.target.kind, kind);
        assert_eq!(
            view.plan.instances[0].roles[0].target,
            context.structural.bindings[0].target
        );
    });
}

#[test]
fn shared_allocator_static_function_selection_survives_preparation() {
    accepts_selected_kind(TargetSymbolKindV1::StaticFunction);
}

#[test]
fn shared_allocator_function_selection_still_prepares() {
    accepts_selected_kind(TargetSymbolKindV1::Function);
}

#[test]
fn shared_allocator_exported_c_selection_retains_the_existing_native_abi() {
    accepts_selected_kind(TargetSymbolKindV1::ExportedCSymbol);
}

#[test]
fn candidate_cannot_replace_the_independently_selected_static_category() {
    with_case(
        TargetSymbolKindV1::StaticFunction,
        |candidate, context, owner| {
            let mut inconsistent = candidate.clone();
            inconsistent.instances[0].selection.target.kind = TargetSymbolKindV1::Function;
            inconsistent.instances[0].roles[0].target.kind = TargetSymbolKindV1::Function;
            assert!(matches!(
                prepare_target_binding_plan_with_work_v1(&inconsistent, context, owner),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::ContractMismatch,
                    ..
                }))
            ));
        },
    );
}

#[test]
fn accepting_an_exported_c_category_does_not_waive_the_selected_helper_abi() {
    with_case(
        TargetSymbolKindV1::ExportedCSymbol,
        |candidate, context, owner| {
            let mut inconsistent = candidate.clone();
            let BoundaryAbi::Native { contract } = &mut inconsistent.instances[0].selection.abi
            else {
                panic!("the independent fixture selects a native ABI");
            };
            contract.pointer_bits = 32;
            inconsistent.instances[0].roles[0].abi =
                inconsistent.instances[0].selection.abi.clone();
            assert!(matches!(
                prepare_target_binding_plan_with_work_v1(&inconsistent, context, owner),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::ContractMismatch,
                    ..
                }))
            ));
        },
    );
}
