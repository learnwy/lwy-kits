#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::render_control::*;
use lwy_codegen::semantic::{
    graph::*, range_protocol::*, request::*, target_resource::*, validate::*,
};
use support::*;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn contract() -> HelperContract {
    HelperContract {
        id: "fixture-helper".into(),
        revision: revision("helper-revision"),
        public_entry: "fixture/雪".into(),
        symbols: vec![HelperSymbol {
            id: "call".into(),
            signature: DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Tuple(vec![]),
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            },
            abi: Some(RenderAbiContract {
                id: "fixture-abi".into(),
                major: 1,
                minor: 0,
                calling_convention: CallingConvention::C,
                target_triple: "fixture-target".into(),
                pointer_bits: 64,
                byte_bits: 8,
                endianness: Endianness::Little,
                layout: AbiLayout::ExactBuildInternal,
                allocator_id: Some("fixture-allocator".into()),
                panic_exception_mode: PanicExceptionMode::NoForeignUnwind,
                thread_contract: revision("thread"),
            }),
        }],
        algorithm_revision: revision("algorithm"),
        data_revisions: vec![revision("data")],
        catalogue_leaves: vec!["fixture/call".into()],
        transitive: vec![],
    }
}
fn corrupt(contract: &mut HelperContract, case: usize) {
    match case {
        0 => contract.id.clear(),
        1 => contract.id = "non ascii 雪".into(),
        2 => contract.symbols[0].id.clear(),
        3 => contract.symbols[0].id = "bad id".into(),
        4 => contract.public_entry = "bad\u{7f}".into(),
        5 => contract.public_entry = "bad\u{85}".into(),
        6 => contract
            .data_revisions
            .push(contract.data_revisions[0].clone()),
        7 => contract.data_revisions[0].major = 0,
        8 => contract
            .catalogue_leaves
            .push(contract.catalogue_leaves[0].clone()),
        9 => contract.catalogue_leaves[0] = "bad leaf".into(),
        10 => contract.algorithm_revision.major = 0,
        11 => contract.revision.major = 0,
        12 => contract.symbols[0].abi.as_mut().unwrap().id.clear(),
        13 => contract.symbols[0].abi.as_mut().unwrap().target_triple = "bad target".into(),
        14 => contract.symbols[0].abi.as_mut().unwrap().pointer_bits = 8,
        15 => contract.symbols[0].abi.as_mut().unwrap().byte_bits = 7,
        16 => contract.symbols[0].abi.as_mut().unwrap().allocator_id = Some(String::new()),
        17 => {
            contract.symbols[0]
                .abi
                .as_mut()
                .unwrap()
                .thread_contract
                .major = 0
        }
        18 => contract.symbols[0].abi.as_mut().unwrap().major = 0,
        _ => contract.data_revisions[0].component.clear(),
    }
}
#[test]
fn unused_helper_metadata_obeys_frozen_ids_public_entry_data_catalogue_and_abi_laws() {
    let (mut request, types, projection) = fixture(None);
    request.helper_contracts.push(contract());
    let mut resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(
        &resource,
        projection.binding.clone(),
        request.limits.clone(),
    );
    assert!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        )
        .is_ok()
    );
    replace(
        &mut resource,
        &mut admission,
        "\"id\":\"fixture-helper\"",
        "\"id\":\"\"",
    );
    assert!(matches!(
        read_target_type_resource_v1(
            &resource.bytes,
            &admission,
            &Bundle(types.rendered.files.clone())
        ),
        Err(TargetResourceReadErrorV1::HelperMismatch)
    ));
    for case in 0..20 {
        let mut request = request.clone();
        corrupt(&mut request.helper_contracts[0], case);
        assert!(
            matches!(
                target_type_resource_v1(&request, &types, &projection),
                Err(TargetResourceReadErrorV1::HelperMismatch)
            ),
            "resource metadata case {case}"
        );
        let (mut range_request, _, projection, range, integers) = range_fixture();
        range_request
            .helper_contracts
            .push(request.helper_contracts[0].clone());
        let validation = RenderValidationContext {
            semantics: range_request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let context = RangeValidationContextV1 {
            validation: &validation,
            range_declaration: &range,
            integer_declarations: &integers,
            approved_bindings: &projection.range_bindings,
        };
        assert!(
            matches!(validate_range_request_v1(&range_request,&context),Err(error)if error.code==RenderRejectCode::ContractMismatch),
            "Range metadata case {case}"
        );
        let probe = Continue;
        assert!(
            matches!(validate_range_source_request_v1(&range_request,&context,&projection.binding,&SourceRenderControlV1{probe:&probe,max_work_between_polls:1}),Err(SourceTypeRenderErrorV1::Rejected(error))if error.code==RenderRejectCode::ContractMismatch),
            "controlled Range metadata case {case}"
        );
    }
}
