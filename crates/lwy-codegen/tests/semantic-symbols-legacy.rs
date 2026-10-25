mod support;
use lwy_codegen::semantic::{graph::*, legacy, symbol::*, validate::*};
use lwy_codegen::{Constant, Decl, Field, SwiftOptions, Ty};
use support::*;
fn binding(ty: u32, name: &str) -> TypeSymbol {
    TypeSymbol {
        key: SymbolKey {
            ty: TypeId(ty),
            role: SymbolRole::Type,
            member: None,
        },
        target: EmittedSymbol {
            module: vec!["model".into()],
            name: name.into(),
            artifact: "model.c".into(),
        },
    }
}
#[test]
fn consumers_require_actual_symbols_and_distinct_alias_bindings() {
    let r = tree();
    let v = validate_request(&r).unwrap();
    let ty = binding(2, "TreeDecimal");
    let alias = AliasSymbol {
        symbol: r.graph.aliases[0].symbol.clone(),
        target: TypeId(2),
        emitted: EmittedSymbol {
            module: vec!["model".into()],
            name: "TreeAlias".into(),
            artifact: "model.c".into(),
        },
    };
    validate_symbols(
        &v,
        std::slice::from_ref(&ty.key),
        std::slice::from_ref(&ty),
        std::slice::from_ref(&alias),
    )
    .unwrap();
    assert_eq!(
        validate_symbols(
            &v,
            std::slice::from_ref(&ty.key),
            &[],
            std::slice::from_ref(&alias)
        )
        .unwrap_err()
        .issue,
        ValidationIssue::Symbol
    );
    assert_eq!(
        validate_symbols(&v, &[], std::slice::from_ref(&ty), &[])
            .unwrap_err()
            .issue,
        ValidationIssue::Symbol
    );
    let mut wrong = alias.clone();
    wrong.target = TypeId(1);
    assert!(validate_symbols(&v, &[], &[], &[wrong]).is_err());
    let duplicate = vec![ty.clone(), ty.clone()];
    assert!(validate_symbols(&v, &[], &duplicate, std::slice::from_ref(&alias)).is_err());
    let mut collision = binding(1, "TreeDecimal");
    collision.target.artifact = "another.c".into();
    assert!(
        validate_symbols(
            &v,
            &[],
            &[ty.clone(), collision],
            std::slice::from_ref(&alias)
        )
        .is_err()
    );
    let mut case_collision = binding(1, "Decimal");
    case_collision.target.artifact = "MODEL.C".into();
    assert!(
        validate_symbols(
            &v,
            &[],
            &[ty.clone(), case_collision],
            std::slice::from_ref(&alias)
        )
        .is_err()
    );
    for path in ["../escape.c", "/absolute.c", "CON.c", "folder/../file.c"] {
        let mut invalid = ty.clone();
        invalid.target.artifact = path.into();
        assert!(validate_symbols(&v, &[], &[invalid], std::slice::from_ref(&alias)).is_err());
    }
}
#[test]
fn legacy_entry_keeps_exact_historical_bytes_docs_constants_and_order() {
    let decls = vec![Decl::Struct {
        name: "Wire".into(),
        doc: Some("Kept documentation".into()),
        fields: vec![
            Field {
                wire: "item_id".into(),
                doc: Some("Exact field doc".into()),
                ty: Ty::UInt64,
                required: true,
            },
            Field {
                wire: "values".into(),
                doc: None,
                ty: Ty::Array(Box::new(Ty::Nullable(Box::new(Ty::String)))),
                required: false,
            },
        ],
    }];
    let constants = vec![Constant {
        ts_name: "PROTOCOL".into(),
        swift_name: "protocolName".into(),
        value: "wire-v1".into(),
        doc: "Stable protocol".into(),
    }];
    let options = SwiftOptions {
        header: "Generated contract",
        namespace: "WireConstants",
        json_type: "JSONValue",
    };
    assert_eq!(
        legacy::render_typescript("Generated contract", &constants, &decls),
        lwy_codegen::render_ts::render("Generated contract", &constants, &decls)
    );
    assert_eq!(
        legacy::render_swift(&options, &constants, &decls),
        lwy_codegen::render_swift::render(&options, &constants, &decls)
    );
}
#[test]
fn lossless_legacy_conversion_has_real_decl_output_without_generic_text() {
    let r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::String)),
            node(
                2,
                TypeShape::Record {
                    identity: identity("Message", DeclarationKind::Record),
                    fields: vec![field("text", 1, false)],
                },
            ),
        ],
        2,
    );
    let v = validate_request(&r).unwrap();
    assert_eq!(
        legacy::declarations(&v).unwrap(),
        vec![Decl::Struct {
            name: "Message".into(),
            doc: None,
            fields: vec![Field {
                wire: "text".into(),
                doc: None,
                ty: Ty::String,
                required: true
            }]
        }]
    );
    let mut recursive = tree();
    recursive.codecs.clear();
    assert_eq!(
        legacy::declarations(&validate_request(&recursive).unwrap())
            .unwrap_err()
            .issue,
        ValidationIssue::LossyLegacy
    );
}
