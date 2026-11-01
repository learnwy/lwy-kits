#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{graph::*, render_control::*, target_resource::*, validate::*};
use std::cell::Cell;
use support::*;
#[test]
fn retained_assembly_requires_original_moved_owner_and_preserves_real_bytes() {
    let (request, types, projection) = fixture(None);
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let prepared = prepare_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut owner,
    )
    .unwrap();
    let mut moved = owner;
    let mut fresh = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        prepared.read_with_work(&mut fresh),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    let second = prepare_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut fresh,
    )
    .unwrap();
    assert!(second.read_with_work(&mut fresh).is_ok());
    assert!(prepared.read_with_work(&mut fresh).is_err());
    assert!(second.read_with_work(&mut moved).is_err());
    drop(second);
    let copied_control = control;
    let mut copied = SourceTargetWorkV1::new(&request, &copied_control, None).unwrap();
    assert!(prepared.read_with_work(&mut copied).is_err());
    let view = prepared.read_with_work(&mut moved).unwrap();
    assert_eq!(view.resource.binding(), &projection.binding);
    assert_eq!(
        view.resource.definition(DefinitionIdV1(0)).unwrap().body,
        DefinitionBodyV1::RequestNode {
            type_id: TypeId(17)
        }
    );
    let bytes = view.artifacts.get(&view.resource_artifact.path).unwrap();
    assert_eq!(digest(bytes), view.resource_artifact.content);
    let legacy = target_type_resource_v1(&request, &types, &projection).unwrap();
    assert_eq!(bytes, legacy.bytes);
    let reopened = read_target_type_resource_v1(
        bytes,
        &TargetResourceAdmissionV1 {
            expected_binding: projection.binding.clone(),
            resource: view.resource_artifact.clone(),
            limits: request.limits.clone(),
        },
        view.artifacts,
    )
    .unwrap();
    assert_eq!(reopened.binding(), view.resource.binding());
    assert_eq!(view.types.rendered.files[0], types.rendered.files[0]);
    moved.unit().unwrap();
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        prepared.read_with_work(&mut moved),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        prepared.read_with_work(&mut moved),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    let polls = probe.1.get();
    drop(prepared);
    assert_eq!(probe.1.get(), polls);
}
#[test]
fn structural_range_view_borrows_authenticated_inputs_and_imports_once() {
    use lwy_codegen::semantic::range_protocol::*;
    let (request, _, projection, declaration, integers) = range_fixture();
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &declaration,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    let range = validate_range_request_v1(&request, &context).unwrap();
    for interval in [1, 256] {
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut owner = SourceTargetWorkV1::from_structural_range(&range, &control).unwrap();
        let imported = owner.performed();
        assert!(imported > 0);
        let inputs = owner.range_inputs().unwrap().unwrap();
        assert!(std::ptr::eq(inputs.request, &request));
        assert!(std::ptr::eq(inputs.validation, &validation));
        assert_eq!(inputs.bindings, range.bindings());
        assert_eq!(inputs.codecs, range.codec_projections());
        owner.unit().unwrap();
        owner.range_inputs().unwrap().unwrap();
        assert_eq!(owner.performed(), imported + 1);
        owner.tighten_steps(owner.performed()).unwrap();
        assert!(owner.unit().is_err());
    }
    for interval in [0, 257] {
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        assert!(SourceTargetWorkV1::from_structural_range(&range, &control).is_err());
        assert_eq!(probe.1.get(), 0);
    }
}
#[test]
fn copied_request_cannot_enter_prepared_assembly_and_pending_stop_wins_rejection() {
    let (request, types, projection) = fixture(None);
    let copied = request.clone();
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        assert!(matches!(
            prepare_target_types_with_work_v1(
                &copied,
                &types,
                &projection,
                &options,
                &validation,
                &mut owner
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::ContractMismatch,
                ..
            }))
        ));
        probe.0.set(stop);
        let error = prepare_target_types_with_work_v1(
            &copied,
            &types,
            &projection,
            &options,
            &validation,
            &mut owner,
        )
        .err()
        .unwrap();
        assert!(matches!(
            (stop, error),
            (
                RenderControlStateV1::Cancelled,
                SourceTypeRenderErrorV1::Cancelled
            ) | (
                RenderControlStateV1::Invalidated,
                SourceTypeRenderErrorV1::Invalidated
            )
        ));
    }
}
