mod support;
use lwy_codegen::semantic::{graph::*, request::*, symbol::*, validate::*};
use support::*;

fn record_request(declaration: &str, member: &str) -> TypeEmissionRequest {
    request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Bool)),
            node(
                2,
                TypeShape::Record {
                    identity: identity(declaration, DeclarationKind::Record),
                    fields: vec![field(member, 1, false)],
                },
            ),
        ],
        2,
    )
}
#[test]
fn semantic_identifiers_reject_discard_but_allow_prefixes_keywords_and_wire_keys() {
    for (declaration, member) in [
        ("Record", "value"),
        ("_Record", "_value"),
        ("Record", "null"),
    ] {
        let mut r = record_request(declaration, member);
        if let TypeShape::Record { fields, .. } = &mut r.graph.nodes[1].shape {
            fields[0].wire_name = "_".into();
        }
        validate_request(&r).unwrap();
    }
    for (declaration, member) in [("_", "value"), ("Record", "_")] {
        assert!(
            validate_request(&record_request(declaration, member)).is_err(),
            "reserved semantic discard admitted"
        );
    }
}
#[test]
fn discard_is_rejected_through_shared_module_case_helper_and_symbol_boundaries() {
    let mut r = record_request("Record", "value");
    if let TypeShape::Record { identity, .. } = &mut r.graph.nodes[1].shape {
        identity.declaration.module.path = vec!["_".into()];
    }
    r.module_names[0].module.path = vec!["_".into()];
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Identity
    );
    let r = request(
        vec![node(
            1,
            TypeShape::Enum {
                identity: identity("Choice", DeclarationKind::Enum),
                cases: vec![EnumCase {
                    name: "_".into(),
                    wire_name: "ordinary-wire-key".into(),
                    constructor_visibility: Visibility::Public,
                }],
            },
        )],
        1,
    );
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Name
    );
    let mut r = record_request("Record", "value");
    let mut h = helper("helper");
    h.symbols[0].signature.parameters.push(ParameterDecl {
        name: "_".into(),
        ty: DeclType::Tuple(vec![]),
        ownership: Ownership::Value,
    });
    r.helper_contracts.push(h);
    assert_eq!(
        validate_request(&r).unwrap_err().issue,
        ValidationIssue::Helper
    );
    r.helper_contracts[0].symbols[0].signature.parameters[0].name = "_value".into();
    let v = validate_request(&r).unwrap();
    let binding = TypeSymbol {
        key: SymbolKey {
            ty: TypeId(2),
            role: SymbolRole::Type,
            member: None,
        },
        target: EmittedSymbol {
            module: vec!["model".into()],
            name: "_".into(),
            artifact: "model.c".into(),
        },
    };
    assert!(validate_symbols(&v, &[], &[binding], &[]).is_err());
}
