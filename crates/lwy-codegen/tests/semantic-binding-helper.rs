#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, target_binding_plan::*, target_resource::*, validate::*,
};
use std::cell::Cell;
#[test]
fn actual_helper_body_bytes_determine_the_external_revision_and_contract() {
    let (mut request, _, _) = baseline::fixture(None);
    let dependency = dependency();
    let requirement = requirement(&dependency);
    request.helper_contracts.push(dependency);
    let mut body = body(request.graph.semantics.clone());
    body.transitive = vec![requirement.clone()];
    let package = target_package();
    let contract = body.contract.clone();
    let roots = vec![requirement.clone()];
    let inputs = FiniteSyntaxHelperInputsV1 {
        contract: &contract,
        package: &package,
        implementation: &package.package,
        dependencies: &roots,
        path: "helpers/array-two.json",
        origins: &[OriginId(1)],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let helper = finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work).unwrap();
    assert_eq!(helper.artifact().content, digest(&helper.artifact().bytes));
    assert_eq!(
        helper.contract().revision.content,
        helper.artifact().content
    );
    assert_eq!(helper.contract().revision.component, helper.contract().id);
    assert!(helper.contract().id.starts_with("lwy.finite.lwy_v1_"));
    assert_eq!(helper.contract().symbols[0].id, "operation");
    assert_eq!(helper.contract().symbols[0].signature, body.signature);
    assert_eq!(helper.contract().symbols[0].abi, None);
    assert_eq!(helper.contract().transitive, vec![requirement]);
    assert!(
        !helper
            .contract()
            .transitive
            .iter()
            .any(|r| r.contract_id == helper.contract().id)
    );
    assert_eq!(helper.requirement().symbols, vec!["operation"]);
    assert_eq!(helper.requirement().revision, helper.contract().revision);
    let decoded: serde_json::Value = serde_json::from_slice(&helper.artifact().bytes).unwrap();
    assert!(decoded.get("revision").is_none());
    assert!(decoded.get("content").is_none());
    assert_eq!(decoded["key"]["arguments"][1]["fields"][0], "2");
    let polls = probe.1.get();
    drop(helper);
    assert_eq!(probe.1.get(), polls);
}
#[test]
fn missing_cyclic_and_extra_helper_closure_never_produces_a_product() {
    let (mut request, _, _) = baseline::fixture(None);
    let mut dependency = dependency();
    let requirement = requirement(&dependency);
    dependency.transitive = vec![requirement.clone()];
    request.helper_contracts.push(dependency);
    let mut body = body(request.graph.semantics.clone());
    body.transitive = vec![requirement.clone()];
    let package = target_package();
    let contract = body.contract.clone();
    let roots = vec![requirement];
    let inputs = FiniteSyntaxHelperInputsV1 {
        contract: &contract,
        package: &package,
        implementation: &package.package,
        dependencies: &roots,
        path: "helper.json",
        origins: &[],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work).is_err());
    request.helper_contracts[0].transitive.clear();
    body.transitive.clear();
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work).is_err());
    body.transitive = roots.clone();
    body.transitive[0].symbols.push("undeclared".into());
    assert!(finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work).is_err());
}
#[test]
fn declaration_and_stale_signature_cannot_take_the_syntax_helper_path() {
    let (mut request, _, _) = baseline::fixture(None);
    let dependency = dependency();
    let requirement = requirement(&dependency);
    request.helper_contracts.push(dependency);
    let mut body = body(request.graph.semantics.clone());
    body.transitive = vec![requirement.clone()];
    let package = target_package();
    let contract = body.contract.clone();
    let roots = vec![requirement];
    let inputs = FiniteSyntaxHelperInputsV1 {
        contract: &contract,
        package: &package,
        implementation: &package.package,
        dependencies: &roots,
        path: "helper.json",
        origins: &[],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    body.key.operation =
        OperationIdentityV1::Declaration(symbol("invented", DeclarationKind::Function));
    assert!(finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work).is_err());
    let mut body = fixture::body(request.graph.semantics.clone());
    body.transitive = roots.clone();
    body.signature.parameters[0].name = "stale".into();
    assert!(matches!(
        finite_syntax_helper_with_work_v1(&request, &body, &inputs, &mut work),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
}
