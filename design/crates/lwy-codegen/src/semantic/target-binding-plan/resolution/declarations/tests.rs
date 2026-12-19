//! Concrete template substitution laws, with explicitly synthetic owner facts.
use super::*;
use crate::semantic::{graph::*, render_control::*, target_resource::SourceTargetWorkV1};
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
fn digest() -> Digest {
    use sha2::{Digest as _, Sha256};
    Digest(format!(
        "{:x}",
        Sha256::digest(b"synthetic substitution contract")
    ))
}
fn symbol(name: &str) -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: "synthetic.substitution".into(),
                version: SemVersion {
                    major: 1,
                    minor: 0,
                    patch: 0,
                    prerelease: None,
                    build: None,
                },
                source: digest(),
            },
            path: vec!["fixture".into()],
        },
        declaration_path: vec![name.into()],
        kind: DeclarationKind::BuiltinType,
        occurrence: None,
    }
}
fn named(name: &str, args: Vec<DeclArgument>) -> DeclType {
    DeclType::Named {
        symbol: symbol(name),
        args,
    }
}
fn signature(parameter: DeclType, returns: DeclType) -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![ParameterDecl {
            name: "value".into(),
            ty: parameter,
            ownership: Ownership::Value,
        }],
        returns,
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
fn request() -> TypeEmissionRequest {
    let revision = Revision {
        component: "synthetic".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest(),
    };
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision,
            nodes: vec![],
            roots: vec![],
            aliases: vec![],
        },
        dialect: Dialect::Rust,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: digest(),
            entries: vec![],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 1_000_000,
        },
    }
}
#[test]
fn mixed_formal_order_substitutes_type_length_and_profile_without_reordering_identity() {
    let array = named(
        "Array",
        vec![
            DeclArgument::Type(DeclType::Parameter(0)),
            DeclArgument::LengthParameter(0),
        ],
    );
    let codec = named(
        "Codec",
        vec![
            DeclArgument::Type(array.clone()),
            DeclArgument::CodecProfileParameter(0),
        ],
    );
    let mut source = signature(array, codec);
    source.type_parameters = vec![TypeParameterDecl {
        name: "T".into(),
        bounds: vec![],
    }];
    source.const_parameters = vec![ConstParameterDecl { name: "N".into() }];
    source.codec_profile_parameters = vec!["P".into()];
    let concrete_array = named(
        "Array",
        vec![
            DeclArgument::Type(named("Bool", vec![])),
            DeclArgument::Length(3),
        ],
    );
    let concrete_codec = named(
        "Codec",
        vec![
            DeclArgument::Type(concrete_array.clone()),
            DeclArgument::CodecProfile(CodecProfile::PortableJsonV1),
        ],
    );
    let mut concrete = signature(concrete_array, concrete_codec);
    concrete.parameters[0].name = "p0".into();
    let operation = symbol("operation");
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(operation.clone()),
        arguments: vec![
            DeclArgument::Length(3),
            DeclArgument::Type(named("Bool", vec![])),
            DeclArgument::CodecProfile(CodecProfile::PortableJsonV1),
        ],
        signature: concrete.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    let input = BindingDeclarationInputV1 {
        declaration: &operation,
        formal_order: &[
            BindingArgumentKindV1::Length,
            BindingArgumentKindV1::Type,
            BindingArgumentKindV1::CodecProfile,
        ],
        type_arguments: &[1],
        length_arguments: &[0],
        profile_arguments: &[2],
        intrinsic_effects: None,
        self_type: None,
    };
    let request = request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    work.with_wire(
        &request,
        |k| {
            let actual = instantiate(&source, &key, &input, "synthetic/operation", k)?;
            assert_eq!(actual.get(), &concrete);
            Ok::<_, E>(())
        },
        super::super::super::error::rejected,
    )
    .unwrap();
    let wrong = BindingDeclarationInputV1 {
        type_arguments: &[0],
        ..input
    };
    assert!(
        work.with_wire(
            &request,
            |k| instantiate(&source, &key, &wrong, "synthetic/operation", k),
            super::super::super::error::rejected
        )
        .is_err()
    );
}
#[test]
fn self_and_effect_substitutions_require_their_actual_owner_inputs() {
    let source = signature(DeclType::SelfType, DeclType::SelfType);
    let mut concrete = signature(named("Bool", vec![]), named("Bool", vec![]));
    concrete.parameters[0].name = "p0".into();
    let operation = symbol("method");
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(operation.clone()),
        arguments: vec![],
        signature: concrete,
        finite_call: FiniteCallV1::Ordinary,
    };
    let self_type = named("Bool", vec![]);
    let input = BindingDeclarationInputV1 {
        declaration: &operation,
        formal_order: &[],
        type_arguments: &[],
        length_arguments: &[],
        profile_arguments: &[],
        intrinsic_effects: None,
        self_type: Some(&self_type),
    };
    let request = request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(
        work.with_wire(
            &request,
            |k| instantiate(&source, &key, &input, "synthetic/method", k),
            super::super::super::error::rejected
        )
        .is_ok()
    );
    let missing = BindingDeclarationInputV1 {
        self_type: None,
        ..input
    };
    assert!(
        work.with_wire(
            &request,
            |k| instantiate(&source, &key, &missing, "synthetic/method", k),
            super::super::super::error::rejected
        )
        .is_err()
    );
    let effects = [OperationRef {
        interface_id: "synthetic.effect".into(),
        version: 1,
        operation: "read".into(),
    }];
    let changed = BindingDeclarationInputV1 {
        intrinsic_effects: Some(&effects),
        ..input
    };
    assert!(
        work.with_wire(
            &request,
            |k| instantiate(&source, &key, &changed, "Q/try_map", k),
            super::super::super::error::rejected
        )
        .is_err()
    );
}

mod self_cleanup;
