use super::super::super::preparation::preparation_test_support as fixture;
use super::*;
use crate::semantic::render_control::*;
fn signature() -> DeclSignature {
    let nested = DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![ParameterDecl {
            name: "value".into(),
            ownership: Ownership::Value,
            ty: DeclType::Named {
                symbol: fixture::symbol("Container", DeclarationKind::Record),
                args: vec![
                    DeclArgument::Type(DeclType::Parameter(0)),
                    DeclArgument::LengthParameter(0),
                    DeclArgument::CodecProfileParameter(0),
                ],
            },
        }],
        returns: DeclType::Parameter(1),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    };
    DeclSignature {
        type_parameters: vec![
            TypeParameterDecl {
                name: "T".into(),
                bounds: vec![],
            },
            TypeParameterDecl {
                name: "U".into(),
                bounds: vec![],
            },
        ],
        const_parameters: vec![ConstParameterDecl { name: "N".into() }],
        codec_profile_parameters: vec!["P".into()],
        parameters: vec![ParameterDecl {
            name: "callback".into(),
            ty: DeclType::Callable(Box::new(nested)),
            ownership: Ownership::Value,
        }],
        returns: DeclType::Parameter(1),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
fn nested(value: &mut DeclSignature) -> &mut DeclSignature {
    let DeclType::Callable(nested) = &mut value.parameters[0].ty else {
        panic!("callable fixture")
    };
    nested
}
fn source(value: &DeclSignature) -> Result<(), E> {
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &super::super::super::assembly::admission::admit::Continue,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let mut tasks = Stack::new();
    tasks.push(Task::Signature(
        value,
        SignatureScope::Local { self_type: false },
    ));
    run(tasks, None, NestedScope::EnclosingDeclaration, &mut k)
}
#[test]
fn task78_source_nested_callable_uses_enclosing_type_length_and_profile_bounds() {
    assert_eq!(source(&signature()), Ok(()));
}
#[test]
fn task78_source_nested_callable_keeps_each_outer_bound_and_rejects_new_binders() {
    let mut bad = signature();
    nested(&mut bad).returns = DeclType::Parameter(2);
    assert_eq!(source(&bad), Err(E::GraphInvalid));
    for argument in [
        DeclArgument::LengthParameter(1),
        DeclArgument::CodecProfileParameter(1),
    ] {
        let mut bad = signature();
        let DeclType::Named { args, .. } = &mut nested(&mut bad).parameters[0].ty else {
            panic!("named fixture")
        };
        if matches!(&argument, DeclArgument::LengthParameter(_)) {
            args[1] = argument;
        } else {
            args[2] = argument;
        }
        assert_eq!(source(&bad), Err(E::GraphInvalid));
    }
    let mut bad = signature();
    nested(&mut bad).type_parameters.push(TypeParameterDecl {
        name: "Inner".into(),
        bounds: vec![],
    });
    assert_eq!(source(&bad), Err(E::GraphInvalid));
}
#[test]
fn task78_source_nested_fix_preserves_local_helper_signature_rules() {
    let mut value = signature();
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &super::super::super::assembly::admission::admit::Continue,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    assert_eq!(structural_signature(&value, &mut k), Err(E::GraphInvalid));
    let types = value.type_parameters.clone();
    let consts = value.const_parameters.clone();
    let profiles = value.codec_profile_parameters.clone();
    let inner = nested(&mut value);
    inner.type_parameters = types;
    inner.const_parameters = consts;
    inner.codec_profile_parameters = profiles;
    assert_eq!(structural_signature(&value, &mut k), Ok(()));
}
