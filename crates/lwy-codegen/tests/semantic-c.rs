mod support;
#[path = "c-support/mod.rs"]
mod c_support;
use c_support::*;
use lwy_codegen::semantic::{graph::*, render::c::*, request::*, symbol::*, validate::*};
use sha2::{Digest as _, Sha256};
use support::*;
#[test]
fn public_c_renderer_returns_identified_sources_real_operations_and_host_metadata() {
    let (r, o) = native();
    let rendered = render_c(&r, &o).unwrap();
    let api = c_module_api(&rendered).unwrap();
    assert!(api.registration.is_some());
    for file in &rendered.files {
        assert_eq!(file.content.0, format!("{:x}", Sha256::digest(&file.bytes)));
        assert!(!file.path.contains(".."));
    }
    let valid = validate_request(&r).unwrap();
    let keys = [
        SymbolKey {
            ty: TypeId(1),
            role: SymbolRole::Constructor,
            member: None,
        },
        SymbolKey {
            ty: TypeId(2),
            role: SymbolRole::Accessor,
            member: Some("leaf".into()),
        },
        SymbolKey {
            ty: TypeId(28),
            role: SymbolRole::CodecIdentity,
            member: None,
        },
    ];
    validate_symbols(&valid, &keys, &rendered.symbols, &rendered.alias_symbols).unwrap();
    let mut missing = rendered.symbols.clone();
    missing.retain(|s| s.key != keys[1]);
    assert!(validate_symbols(&valid, &keys, &missing, &rendered.alias_symbols).is_err());
    for mapping in &rendered.origins.mappings {
        let f = rendered
            .files
            .iter()
            .find(|f| f.path == mapping.artifact)
            .unwrap();
        assert_eq!(mapping.artifact_content, f.content);
        assert!(mapping.generated.end <= f.bytes.len() as u64);
        assert!(matches!(
            f.kind,
            ArtifactKind::Header | ArtifactKind::TargetSource
        ));
    }
    assert!(rendered.symbols.iter().all(|s| s.target.name.len() <= 31));
    let mut corrupt = rendered.clone();
    corrupt
        .files
        .iter_mut()
        .find(|f| f.kind == ArtifactKind::Manifest)
        .unwrap()
        .bytes
        .push(b' ');
    assert!(c_module_api(&corrupt).is_err());
}
#[test]
fn low_positive_output_work_and_file_limits_and_cancellation_reject_atomically() {
    for (steps, bytes, files) in [(1, 1000000, 20), (1000000, 1, 20), (1000000, 1000000, 2)] {
        let mut r = admitted(request(
            vec![node(1, TypeShape::Scalar(ScalarKind::Unit))],
            1,
        ));
        r.limits.steps = steps;
        r.limits.artifact_bytes = bytes;
        r.limits.artifact_files = files;
        assert_eq!(
            render_c(&r, &options()).unwrap_err().code,
            RenderRejectCode::Limit
        );
    }
    let r = admitted(tree());
    let mut o = options();
    o.cancelled = &|| true;
    assert_eq!(render_c(&r, &o).unwrap_err().code, RenderRejectCode::Limit);
    let count = std::cell::Cell::new(0);
    let stop = || {
        let n = count.get() + 1;
        count.set(n);
        n > 2000
    };
    o.cancelled = &stop;
    assert_eq!(render_c(&r, &o).unwrap_err().code, RenderRejectCode::Limit);
    assert!(count.get() > 2000);
}
#[test]
fn helper_abi_revision_symbol_signature_and_factory_identity_are_exact() {
    let (r, o) = native();
    let mut missing = o;
    missing
        .helpers
        .retain(|h| h.api != CHelperApi::NumericValue);
    assert_eq!(
        render_c(&r, &missing).unwrap_err().code,
        RenderRejectCode::MissingHelper
    );
    for change in 0..4 {
        let (r, mut o) = native();
        match change {
            0 => o.helpers[0].contract.revision.patch += 1,
            1 => o.helpers[0].contract.symbols[0]
                .signature
                .parameters
                .clear(),
            2 => {
                o.helpers[0].contract.symbols[0]
                    .abi
                    .as_mut()
                    .unwrap()
                    .pointer_bits = 32
            }
            _ => o.factories[0].identity.declaration.module.package.source = digest('f'),
        }
        assert_eq!(
            render_c(&r, &o).unwrap_err().code,
            RenderRejectCode::ContractMismatch
        );
    }
    let (r, mut o) = native();
    o.factories[0].revision = 0;
    assert_eq!(
        render_c(&r, &o).unwrap_err().issue,
        ValidationIssue::Conversion
    );
    let (mut r, o) = native();
    r.graph.major = 2;
    assert_eq!(render_c(&r, &o).unwrap_err().issue, ValidationIssue::Schema);
}
#[test]
fn nominal_source_content_specialization_and_factory_revision_affect_module_identity() {
    let (r, o) = native();
    let first = render_c(&r, &o).unwrap();
    let mut changed = r.clone();
    if let TypeShape::Union { identity, .. } = &mut changed.graph.nodes[1].shape {
        identity.declaration.module.package.source = digest('e');
    }
    changed.module_names.push(ModuleName {
        module: match &changed.graph.nodes[1].shape {
            TypeShape::Union { identity, .. } => identity.declaration.module.clone(),
            _ => unreachable!(),
        },
        target: vec!["different".into()],
    });
    let second = render_c(&changed, &o).unwrap();
    assert_ne!(
        c_module_api(&first).unwrap().module,
        c_module_api(&second).unwrap().module
    );
    let mut o = o;
    o.factories[0].revision = 8;
    let third = render_c(&r, &o).unwrap();
    assert_ne!(first.files, third.files);
}
#[test]
fn union_cases_can_reuse_field_names_without_shared_symbol_schema_changes() {
    let mut r = tree();
    let TypeShape::Union { cases, .. } = &mut r.graph.nodes[1].shape else {
        unreachable!()
    };
    cases[1].fields[0].name = "value".into();
    let r = admitted(r);
    let rendered = render_c(&r, &options()).unwrap();
    for member in ["leaf", "branch"] {
        assert!(rendered.symbols.iter().any(|s| s.key
            == SymbolKey {
                ty: TypeId(2),
                role: SymbolRole::Accessor,
                member: Some(member.into())
            }));
    }
}
#[test]
fn pure_bytes_and_numeric_modules_import_only_their_actual_public_families() {
    for (kind, owner) in [
        (ScalarKind::Bytes, CHelperApi::Bytes),
        (ScalarKind::UInt64, CHelperApi::NumericValue),
        (ScalarKind::Regex, CHelperApi::Regex),
    ] {
        let r = admitted(request(vec![node(1, TypeShape::Scalar(kind))], 1));
        let o = options();
        let rendered = render_c(&r, &o).unwrap();
        assert!(rendered.helper_requirements.iter().any(|h| {
            h.contract_id
                == o.helpers
                    .iter()
                    .find(|b| b.api == owner)
                    .unwrap()
                    .contract
                    .id
        }));
        assert!(!rendered.helper_requirements.iter().any(|h| {
            h.contract_id
                == o.helpers
                    .iter()
                    .find(|b| b.api == CHelperApi::Codec)
                    .unwrap()
                    .contract
                    .id
        }));
    }
}
#[test]
fn hostile_wire_names_remain_data_and_reserved_native_exports_reject() {
    let mut r = admitted(request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::String)),
            node(
                2,
                TypeShape::Record {
                    identity: identity("Hostile", DeclarationKind::Record),
                    fields: vec![field("value", 1, false)],
                },
            ),
        ],
        2,
    ));
    let TypeShape::Record { fields, .. } = &mut r.graph.nodes[1].shape else {
        unreachable!()
    };
    fields[0].wire_name = "\"\n??/\\\0😀".into();
    r.codecs.push(codec(2));
    render_c(&r, &options()).unwrap();
    for name in [
        "switch",
        "NULL",
        "uint64_t",
        "LWY_VALUE_OK",
        "_private",
        "UINT64_MAX",
        "CHAR_MAX",
        "LONG_MAX",
        "CHAR_BIT",
        "SCHAR_MIN",
        "SCHAR_MAX",
        "UCHAR_MAX",
        "CHAR_MIN",
        "MB_LEN_MAX",
        "SHRT_MIN",
        "SHRT_MAX",
        "USHRT_MAX",
        "INT_MIN",
        "INT_MAX",
        "UINT_MAX",
        "LONG_MIN",
        "ULONG_MAX",
        "LLONG_MIN",
        "LLONG_MAX",
        "ULLONG_MAX",
        "offsetof",
        "PTRDIFF_MIN",
        "SIZE_MAX",
        "WCHAR_MAX",
        "SIG_ATOMIC_MAX",
        "INTMAX_C",
    ] {
        let mut r = admitted(request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Unit)),
                node(2, TypeShape::Callable(callable())),
            ],
            2,
        ));
        r.native_exports.push(RenderExport {
            function: symbol("f", DeclarationKind::Function),
            callable: TypeId(2),
            type_arguments: vec![],
            const_arguments: vec![],
            name: name.into(),
            abi: c_abi(),
        });
        match render_c(&r, &options()) {
            Err(error) => assert_eq!(error.issue, ValidationIssue::Export),
            Ok(_) => panic!("reserved native export was accepted: {name}"),
        }
    }
    // C-owned macro rejection is exact; do not ban ordinary uppercase exports.
    for name in [
        "model_export",
        "MODEL_EXPORT",
        "CHAR_MAXIMUM",
        "LONG_REPORT_MAX",
        "offsetof_value",
    ] {
        let mut r = admitted(request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Unit)),
                node(2, TypeShape::Callable(callable())),
            ],
            2,
        ));
        r.native_exports.push(RenderExport {
            function: symbol("f", DeclarationKind::Function),
            callable: TypeId(2),
            type_arguments: vec![],
            const_arguments: vec![],
            name: name.into(),
            abi: c_abi(),
        });
        let rendered = render_c(&r, &options()).unwrap();
        assert_eq!(
            c_module_api(&rendered).unwrap().native_exports[0].name,
            name
        );
    }
}
