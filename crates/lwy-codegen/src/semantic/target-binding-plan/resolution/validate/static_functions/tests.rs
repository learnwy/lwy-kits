//! Exercise actual index dispatch with raw metadata separate from candidate/expected rows.
use super::*;
use crate::semantic::target_resource::DeclarationBodyV1;
mod fixture;
use fixture::Fixture;

#[test]
fn static_function_requires_independent_callable_header_and_exact_source_origin() {
    let mut f = Fixture::new();
    assert!(f.check(&f.expected).is_ok());
    let mut function = Fixture::new();
    let BuiltinSourceRef::Symbol(symbol) = &mut function.source else {
        unreachable!()
    };
    symbol.kind = DeclarationKind::Function;
    function.headers[0].symbol = symbol.clone();
    function.request.origins.entries[0].symbol = Some(symbol.clone());
    function.expected[0].source = function.source.clone();
    assert!(function.check(&function.expected).is_ok());
    let header = f.headers[0].clone();
    f.headers.clear();
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    f.headers.push(header.clone());
    f.headers[0].body = DeclarationBodyV1::IdentityOnly;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    f.headers[0] = header.clone();
    f.headers[0].origin = OriginId(2);
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    f.headers[0] = header;
    f.request.origins.entries[0].source = None;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    let mut f = Fixture::new();
    f.request.origins.entries[0].transform = OriginTransform::Synthetic;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    let mut f = Fixture::new();
    f.request.origins.entries[0]
        .symbol
        .as_mut()
        .unwrap()
        .occurrence = Some(86);
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    for change in 0..3 {
        let mut f = Fixture::new();
        match change {
            0 => f.headers[0].symbol.module.package.source = Digest("f".repeat(64)),
            1 => f.headers[0].symbol.module.path.push("foreign".into()),
            _ => f.headers[0].symbol.occurrence = Some(86),
        }
        assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    }
}
#[test]
fn candidate_and_expected_cannot_replace_original_static_metadata_or_source() {
    let mut f = Fixture::new();
    let BuiltinSourceRef::Symbol(symbol) = &mut f.expected[0].source else {
        unreachable!()
    };
    symbol.occurrence = Some(86);
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    let mut f = Fixture::new();
    f.static_only = false;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    f.category = BindingBuiltinCategoryV1::Constructor;
    f.static_only = true;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    let f = Fixture::new();
    f.with_inputs(|inputs, k| {
        let mut raw = inputs.builtins[0];
        raw.signature = None;
        assert!(matches!(
            validate(&f.expected[0], &raw, &inputs.view, k),
            Err(E::IndexMismatch)
        ));
        Ok(())
    })
    .unwrap();
    // Both candidate and expected disposition change; authoritative category does not.
    let mut f = Fixture::new();
    f.expected[0].disposition = LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::Type);
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    for kind in [
        DeclarationKind::Case,
        DeclarationKind::Operation,
        DeclarationKind::Constant,
    ] {
        let mut f = Fixture::new();
        let BuiltinSourceRef::Symbol(symbol) = &mut f.source else {
            unreachable!()
        };
        symbol.kind = kind;
        f.expected[0].source = f.source.clone();
        assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    }
}
#[test]
fn static_callable_dispositions_reject_and_ordinary_categories_keep_their_rules() {
    let mut f = Fixture::new();
    let BuiltinSourceRef::Symbol(symbol) = &f.source else {
        unreachable!()
    };
    let symbol = symbol.clone();
    for disposition in [
        LeafDispositionKindV1::CallableTemplate {
            declaration: symbol.clone(),
            signature: f.signature.clone(),
        },
        LeafDispositionKindV1::FiniteDeclarationTemplate {
            declaration: symbol.clone(),
            signature: f.signature.clone(),
            kind: DeclarationFiniteKindV1::SlotRequest,
        },
    ] {
        f.expected[0].disposition = disposition;
        assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
    }
    f.static_only = false;
    f.expected[0].disposition = LeafDispositionKindV1::CallableTemplate {
        declaration: symbol,
        signature: f.signature.clone(),
    };
    for category in [
        BindingBuiltinCategoryV1::Function,
        BindingBuiltinCategoryV1::Constructor,
        BindingBuiltinCategoryV1::Intrinsic,
    ] {
        f.category = category;
        assert!(f.check(&f.expected).is_ok());
    }
    let mut f = Fixture::new();
    f.category = BindingBuiltinCategoryV1::Intrinsic;
    f.headers.clear(); // Preserve the existing Intrinsic/static rule.
    assert!(f.check(&f.expected).is_ok());
    for (category, reason) in [
        (BindingBuiltinCategoryV1::Type, IdentityReasonV1::Type),
        (
            BindingBuiltinCategoryV1::Constraint,
            IdentityReasonV1::Constraint,
        ),
        (BindingBuiltinCategoryV1::Schema, IdentityReasonV1::Schema),
        (
            BindingBuiltinCategoryV1::Boundary,
            IdentityReasonV1::Boundary,
        ),
    ] {
        f.category = category;
        f.expected[0].disposition = LeafDispositionKindV1::IdentityOnly(reason);
        assert!(f.check(&f.expected).is_ok());
    }
    let BuiltinSourceRef::Symbol(symbol) = &mut f.source else {
        unreachable!()
    };
    symbol.kind = DeclarationKind::Constant;
    f.expected[0].source = f.source.clone();
    f.expected[0].disposition = LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::Constant);
    assert!(f.check(&f.expected).is_ok());
}

#[test]
fn static_association_rejects_with_an_otherwise_valid_checked_path() {
    let mut f = Fixture::new();
    f.associated();
    f.static_only = false;
    assert!(f.check(&f.expected).is_ok());
    f.static_only = true;
    assert!(matches!(f.check(&f.expected), Err(E::IndexMismatch)));
}

#[test]
fn static_identity_cannot_select_an_instance_even_with_a_callable_resource_header() {
    use crate::semantic::target_types::*;
    let f = Fixture::new();
    f.with_inputs(|inputs, k| {
        let BuiltinSourceRef::Symbol(symbol) = &f.source else {
            unreachable!()
        };
        let DeclarationBodyV1::Callable { signature } = &f.headers[0].body else {
            unreachable!()
        };
        let revision = &f.expected[0].semantics;
        let instance = BindingInstanceV1 {
            leaf: "C/derive".into(),
            key: ConcreteBindingKeyV1 {
                operation: OperationIdentityV1::Declaration(symbol.clone()),
                arguments: vec![],
                signature: signature.clone(),
                finite_call: FiniteCallV1::Ordinary,
            },
            signature_basis: SignatureBasisV1::DeclarationSignature(signature.clone()),
            normalized_signature: signature.clone(),
            visibility: TargetVisibilityV1::OwnerModule,
            convention: TargetConventionV1::Leaf,
            selection: TargetHelperBindingV1 {
                requirement: HelperRequirement {
                    contract_id: "synthetic".into(),
                    revision: revision.clone(),
                    symbols: vec!["derive".into()],
                },
                symbol_id: "derive".into(),
                declaration: signature.clone(),
                target: TargetSymbol {
                    package: inputs.package.package.clone(),
                    module: vec![],
                    name: "derive".into(),
                    kind: TargetSymbolKindV1::Function,
                },
                abi: BoundaryAbi::LanguageModule {
                    contract: revision.clone(),
                },
                convention: TargetConventionV1::Leaf,
                contract: revision.clone(),
            },
            roles: vec![],
            control: None,
            requirements: vec![],
            origins: vec![OriginId(1)],
        };
        assert!(matches!(
            crate::semantic::target_binding_plan::declarations::validate(
                &instance,
                &f.expected[0],
                inputs,
                k
            ),
            Err(E::IdentityMismatch)
        ));
        let mut callable = f.expected[0].clone();
        callable.disposition = LeafDispositionKindV1::CallableTemplate {
            declaration: symbol.clone(),
            signature: signature.clone(),
        };
        // The same instance reaches declaration lookup for a callable row. The
        // static rejection above is not a malformed instance failing everywhere.
        assert!(matches!(
            crate::semantic::target_binding_plan::declarations::validate(
                &instance, &callable, inputs, k
            ),
            Err(E::Resource(R::MissingReference))
        ));
        Ok(())
    })
    .unwrap();
}
