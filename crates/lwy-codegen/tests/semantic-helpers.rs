mod support;
use lwy_codegen::semantic::{graph::*, request::*, validate::*};
use support::*;
#[test]
fn helper_closure_uses_exact_revision_and_symbol_identity() {
    let mut r = request(vec![node(1, TypeShape::Scalar(ScalarKind::Unit))], 1);
    let mut high = helper("high");
    high.transitive.push(requirement("low"));
    r.helper_contracts = vec![high, helper("low")];
    let v = validate_request(&r).unwrap();
    v.validate_helper_requirements(&[requirement("high")])
        .unwrap();
    assert!(
        v.helper_requirements()
            .iter()
            .any(|h| h.contract_id == "low" && h.symbols.contains(&"create".into()))
    );
    let mut needed = requirement("low");
    needed.revision.patch += 1;
    assert_eq!(
        v.validate_helper_requirements(&[needed]).unwrap_err().code,
        RenderRejectCode::ContractMismatch
    );
    let mut needed = requirement("low");
    needed.symbols = vec!["missing".into()];
    assert_eq!(
        v.validate_helper_requirements(&[needed]).unwrap_err().code,
        RenderRejectCode::MissingHelper
    );
    r.helper_contracts.pop();
    assert_eq!(
        validate_request(&r).unwrap_err().code,
        RenderRejectCode::MissingHelper
    );
}
#[test]
fn helper_cycles_duplicate_declarations_and_malformed_signatures_reject() {
    let mut r = request(vec![node(1, TypeShape::Scalar(ScalarKind::Unit))], 1);
    let mut a = helper("a");
    a.transitive.push(requirement("b"));
    let mut b = helper("b");
    b.transitive.push(requirement("a"));
    r.helper_contracts = vec![a, b];
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Helper
    );
    r.helper_contracts[1].transitive.clear();
    let duplicate = r.helper_contracts[1].symbols[0].clone();
    r.helper_contracts[1].symbols.push(duplicate);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Helper
    );
    r.helper_contracts[1].symbols.pop();
    r.helper_contracts[1].symbols[0].signature.returns = DeclType::Parameter(0);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Helper
    );
}
#[test]
fn derived_capabilities_cannot_claim_executable_or_unordered_shapes() {
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Unit)),
            node(2, TypeShape::Callable(callable())),
        ],
        2,
    );
    r.graph.nodes[1].derives.push(Derive {
        protocol: "Eq".into(),
        codec_profile: None,
    });
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Kind
    );
    r.graph.nodes[1].shape = TypeShape::Map {
        key: TypeId(1),
        value: TypeId(1),
    };
    r.graph.nodes[1].derives[0].protocol = "Ord".into();
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Kind
    );
}
