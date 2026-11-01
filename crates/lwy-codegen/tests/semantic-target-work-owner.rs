#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{
    range_protocol::*, render_control::*, target_resource::*, validate::*,
};
use std::cell::Cell;
use support::*;
#[test]
fn composed_output_survives_inputs_and_keeps_structural_resource_bytes() {
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let (output, expected, admission) = {
        let (request, types, projection) = fixture(None);
        let structural = composition_options(&request, &projection);
        let inputs = TargetResourceInputsV1 {
            declarations: vec![],
            support_types: vec![],
        };
        let options = SourceTargetRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &projection.binding,
            resource_inputs: &inputs,
            control,
        };
        let validation = RenderValidationContext {
            semantics: request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let expected = target_type_resource_v1(&request, &types, &projection).unwrap();
        let admission = admission(
            &expected,
            projection.binding.clone(),
            request.limits.clone(),
        );
        let mut work = SourceTargetWorkV1::new(&request, &options.control, None).unwrap();
        let mut bytes = work.buffer(3).unwrap();
        work.append(&mut bytes, b"abc").unwrap();
        let bytes = work.finish(bytes).unwrap();
        assert_eq!(work.digest(&bytes).unwrap(), digest(b"abc"));
        assert_eq!(
            work.compare_bytes(b"", b"").unwrap(),
            std::cmp::Ordering::Equal
        );
        let closure =
            target_definition_closure_with_work_v1(&request, &types.api, &inputs, &mut work)
                .unwrap();
        assert_eq!(closure.definitions, projection.definitions);
        let output = assemble_source_target_types_with_work_v1(
            &request,
            &types,
            &projection,
            &options,
            &validation,
            &mut work,
        )
        .unwrap();
        (output, expected, admission)
    };
    let types = output.read(&control).unwrap();
    assert_eq!(types.rendered.files.last().unwrap(), &expected);
    let reader = read_target_type_resource_v1(
        &expected.bytes,
        &admission,
        &Bundle(types.rendered.files.clone()),
    )
    .unwrap();
    assert_eq!(reader.binding(), output.binding());
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    let polls = probe.1.get();
    drop(output);
    assert_eq!(probe.1.get(), polls);
}
#[test]
fn authenticated_range_work_is_imported_once_across_all_shared_stages() {
    let (request, types, projection, range, integers) = range_fixture();
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    let range = validate_range_source_request_v1(&request, &context, &projection.binding, &control)
        .unwrap();
    let structural = composition_options(&request, &projection);
    let inputs = TargetResourceInputsV1 {
        declarations: projection.declarations.clone(),
        support_types: vec![],
    };
    let options = SourceTargetRenderOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &projection.binding,
        resource_inputs: &inputs,
        control,
    };
    let mut work = SourceTargetWorkV1::new(&request, &options.control, Some(&range)).unwrap();
    let imported = work.performed();
    assert!(imported > 0);
    let api = range_module_api_v1(&types.rendered).unwrap();
    let mut plain = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    for owner in [&mut work, &mut plain] {
        for _ in 0..257 {
            owner.unit().unwrap();
        }
        target_definition_closure_with_work_v1(&request, &types.api, &inputs, owner).unwrap();
        let artifact =
            range_module_artifact_with_work_v1(&api, "lwy.range.module.v1.json", owner).unwrap();
        assert_eq!(&artifact, types.rendered.files.last().unwrap());
    }
    assert_eq!(work.performed() - plain.performed(), imported);
    let before = work.performed();
    let output = assemble_source_target_types_with_work_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        &mut work,
    )
    .unwrap_or_else(|error| {
        panic!(
            "Range assembly failed: error={error:?}; imported={imported}; before={before}; \
             current={}; steps={}",
            work.performed(),
            request.limits.steps,
        )
    });
    let separate = assemble_source_target_types_v1(
        &request,
        &types,
        &projection,
        &options,
        &validation,
        Some(&range),
    )
    .unwrap();
    assert_eq!(
        output.read(&control).unwrap(),
        separate.read(&control).unwrap()
    );
    // Same assembly cost, without using a poll count as a work ledger.
    let mut fresh = SourceTargetWorkV1::new(&request, &options.control, Some(&range)).unwrap();
    drop(
        assemble_source_target_types_with_work_v1(
            &request,
            &types,
            &projection,
            &options,
            &validation,
            &mut fresh,
        )
        .unwrap(),
    );
    assert_eq!(work.performed() - before, fresh.performed() - imported);
    let replacement = request.clone();
    assert!(matches!(
        SourceTargetWorkV1::new(&replacement, &control, Some(&range)),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    // A previously latched Range stop must survive even if a caller's flag clears.
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        range.read(&control),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    probe.0.set(RenderControlStateV1::Continue);
    assert!(matches!(
        target_type_resource_with_work_v1(&request, &types, &projection, &mut work),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    probe.0.set(RenderControlStateV1::Cancelled);
    assert_eq!(work.poll(), Err(SourceTypeRenderErrorV1::Invalidated));
}

#[test]
fn canonical_range_handoff_matches_final_bytes_and_fresh_reader_after_inputs_drop() {
    let probe = CompositionProbe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let (output, expected_resource, expected_range, declarations, limits) = {
        let (request, types, mut projection, declaration, integers) = range_fixture();
        // Force canonicalization to change the order of real Range metadata.
        projection.declarations.reverse();
        projection.helper_imports.reverse();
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
        let range =
            validate_range_source_request_v1(&request, &context, &projection.binding, &control)
                .unwrap();
        let structural = composition_options(&request, &projection);
        let inputs = TargetResourceInputsV1 {
            declarations: projection.declarations.clone(),
            support_types: vec![],
        };
        let options = SourceTargetRenderOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &projection.binding,
            resource_inputs: &inputs,
            control,
        };
        let expected_resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let expected_range = range_module_api_v1(&types.rendered).unwrap();
        let mut work = SourceTargetWorkV1::new(&request, &options.control, Some(&range)).unwrap();
        let output = assemble_source_target_types_with_work_v1(
            &request,
            &types,
            &projection,
            &options,
            &validation,
            &mut work,
        )
        .unwrap();
        (
            output,
            expected_resource,
            expected_range,
            projection.declarations.clone(),
            request.limits.clone(),
        )
    };
    let actual = output.read(&control).unwrap();
    let resource = actual.rendered.files.last().unwrap();
    assert_eq!(resource, &expected_resource);
    assert_eq!(resource.content, digest(&resource.bytes));
    let admission = admission(resource, output.binding().clone(), limits);
    let reader = read_target_type_resource_v1(
        &resource.bytes,
        &admission,
        &Bundle(actual.rendered.files.clone()),
    )
    .unwrap();
    assert_eq!(reader.binding(), output.binding());
    assert_eq!(reader.range_api(), Some(&expected_range));
    for declaration in &declarations {
        assert_eq!(
            reader.declaration(&declaration.symbol).unwrap(),
            declaration
        );
    }
    for operation in &actual.api.operations {
        assert_eq!(
            reader
                .operation(
                    output.binding(),
                    operation.type_id,
                    operation.role,
                    operation.member.clone(),
                    None,
                )
                .unwrap(),
            operation
        );
    }
    for file in &actual.rendered.files[..actual.rendered.files.len() - 1] {
        let admitted = reader.artifact(&file.path).unwrap();
        assert_eq!(admitted.bytes, file.bytes.len() as u64);
        assert_eq!(admitted.content, file.content);
    }
    drop(reader);
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        output.read(&control),
        Err(SourceTypeRenderErrorV1::Invalidated)
    ));
    let polls = probe.1.get();
    drop(output);
    assert_eq!(probe.1.get(), polls);
}
