//! Type aliases and source origins are measured against actual declaration bytes.
use super::super::super::representation::*;
use super::super::super::{names::GraphName, type_text::StorageNames};
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::render_control::*;
use crate::semantic::validate::RenderRejectCode;
use crate::semantic::{graph::*, request::*, symbol::*, target_resource::SourceTargetWorkV1};
#[test]
fn nominal_alias_symbols_and_origin_ranges_point_into_the_actual_file() {
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 5_000_000;
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let path = "types.d.ts".to_owned();
    let module = vec!["types".to_owned()];
    let names = [GraphName {
        id: TypeId(7),
        local: "Concrete".into(),
        module: module.clone(),
        artifact: path.clone(),
        origin: OriginId(3),
    }];
    let ty = TypeIr {
        id: TypeId(7),
        origin: OriginId(3),
        storage: StorageIr::Scalar(ScalarStorage::CheckedBigInt(ScalarKind::UInt64)),
    };
    let mut alias_symbol = frame();
    alias_symbol.declaration_path = vec!["Index".into()];
    let alias = TypeAlias {
        symbol: alias_symbol.clone(),
        target: TypeId(7),
        visibility: Visibility::Public,
        origin: OriginId(4),
    };
    let aliases = [AliasPlan {
        source: &alias,
        local: "Index",
    }];
    let ports = StorageNames {
        root: "Value",
        owned: "Owned",
        token: "Token",
        presence: "Presence",
        scalars: super::super::super::scalar_image::ScalarPorts {
            values: "Values",
            standard: "Standard",
        },
    };
    let types = [&ty];
    let batch = emit(
        &TypeBatchInput {
            path: &path,
            module: &module,
            types: &types,
            names: &names,
            aliases: &aliases,
            ports: &ports,
            imports: &[],
            glue_origin: OriginId(2),
        },
        &mut owner,
    )
    .unwrap();
    assert_eq!(batch.symbols[0].key.ty, TypeId(7));
    assert_eq!(batch.aliases[0].symbol, alias_symbol);
    assert_eq!(batch.aliases[0].target, TypeId(7));
    let text = std::str::from_utf8(&batch.file.bytes).unwrap();
    assert!(text.starts_with("export{};\n"));
    assert!(!text.contains("brand"));
    let glue = batch
        .mappings
        .iter()
        .find(|m| m.role == MappingRole::GeneratedGlue)
        .unwrap();
    assert_eq!(
        &text[glue.generated.start as usize..glue.generated.end as usize],
        "export{};\n"
    );
    let alias_span = batch
        .bindings
        .iter()
        .find(|b| b.target.name == "Index")
        .unwrap();
    assert_eq!(
        &text[alias_span.declaration_start as usize..alias_span.declaration_end as usize],
        "export type Index=Concrete;\n"
    );
    let alias_mapping = batch
        .mappings
        .iter()
        .find(|m| m.origins == [OriginId(4)])
        .unwrap();
    assert_eq!(alias_mapping.generated.start, alias_span.declaration_start);
    assert_eq!(alias_mapping.generated.end, alias_span.declaration_end);
    assert_eq!(alias_mapping.artifact_content, batch.file.content);
    assert_eq!(batch.file.content, owner.digest(&batch.file.bytes).unwrap());
}
#[test]
fn transformed_alias_collision_does_not_publish_a_type_batch() {
    let request = super::super::super::text::tests::request();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let path = "types.d.ts".to_owned();
    let module = vec!["types".to_owned()];
    let names = [GraphName {
        id: TypeId(7),
        local: "Concrete".into(),
        module: module.clone(),
        artifact: path.clone(),
        origin: OriginId(3),
    }];
    let ty = TypeIr {
        id: TypeId(7),
        origin: OriginId(3),
        storage: StorageIr::Scalar(ScalarStorage::Boolean),
    };
    let alias = TypeAlias {
        symbol: frame(),
        target: TypeId(7),
        visibility: Visibility::Public,
        origin: OriginId(4),
    };
    let aliases = [AliasPlan {
        source: &alias,
        local: "concrete",
    }];
    let ports = StorageNames {
        root: "Value",
        owned: "Owned",
        token: "Token",
        presence: "Presence",
        scalars: super::super::super::scalar_image::ScalarPorts {
            values: "Values",
            standard: "Standard",
        },
    };
    let types = [&ty];
    let error = emit(
        &TypeBatchInput {
            path: &path,
            module: &module,
            types: &types,
            names: &names,
            aliases: &aliases,
            ports: &ports,
            imports: &[],
            glue_origin: OriginId(2),
        },
        &mut owner,
    )
    .err()
    .expect("colliding type aliases must reject");
    let SourceTypeRenderErrorV1::Rejected(error) = error else {
        panic!("name collision rejection");
    };
    assert_eq!(error.code, RenderRejectCode::NameCollision);
    assert!(
        error
            .diagnostics
            .iter()
            .any(|d| d.origin == Some(OriginId(4)) && d.related == [OriginId(3)])
    );
}
#[test]
fn actual_type_artifact_is_admitted_by_the_retained_shared_resource_assembly() {
    use crate::semantic::{target_resource::*, target_types::*};
    let mut request = super::super::super::text::tests::request();
    request.limits.steps = 10_000_000;
    request.limits.artifact_bytes = 100_000;
    request.graph.nodes.push(TypeNode {
        id: TypeId(7),
        origin: OriginId(1),
        shape: TypeShape::Scalar(ScalarKind::UInt64),
        derives: vec![],
    });
    request.graph.roots.push(TypeId(7));
    request.origins.entries.push(OriginEntry {
        id: OriginId(1),
        source: None,
        parents: vec![],
        transform: OriginTransform::Synthetic,
        symbol: None,
        instance: None,
        helper: None,
    });
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    with_assembly(&request, &control, |options, validation, owner| {
        let view =
            prepare_target_type_view_with_work_v1(&request, options, validation, owner).unwrap();
        let ir = type_ir(&view, owner).unwrap();
        let path = "types.d.ts".to_owned();
        let module = vec!["types".to_owned()];
        let names = [GraphName {
            id: TypeId(7),
            local: "ExactCount".into(),
            module: module.clone(),
            artifact: path.clone(),
            origin: OriginId(1),
        }];
        let ports = StorageNames {
            root: "Value",
            owned: "Owned",
            token: "Token",
            presence: "Presence",
            scalars: super::super::super::scalar_image::ScalarPorts {
                values: "Values",
                standard: "Standard",
            },
        };
        let selected = [&ir[0]];
        let batch = emit(
            &TypeBatchInput {
                path: &path,
                module: &module,
                types: &selected,
                names: &names,
                aliases: &[],
                ports: &ports,
                imports: &[],
                glue_origin: OriginId(1),
            },
            owner,
        )
        .unwrap();
        let TypeBatch {
            file,
            symbols,
            aliases,
            bindings,
            mappings,
        } = batch;
        let expected_target = symbols[0].target.clone();
        let expected_content = file.content.clone();
        let mut origins = request.origins.clone();
        origins.mappings = mappings;
        let types = TargetTypesV1 {
            rendered: RenderedTypes {
                files: vec![file],
                symbols,
                alias_symbols: aliases,
                helper_requirements: vec![],
                origins,
            },
            api: TargetTypeApiV1 {
                schema: "lwy.target-type-api".into(),
                major: 1,
                minor: 0,
                dialect: request.dialect.clone(),
                operations: vec![],
                frames: vec![],
                requirements: vec![],
            },
        };
        let closure = target_definition_closure_with_work_v1(
            &request,
            &types.api,
            options.resource_inputs,
            owner,
        )
        .unwrap();
        let projection = TargetResourceProjectionV1 {
            binding: options.binding.clone(),
            declarations: closure.declarations,
            definitions: closure.definitions,
            type_map: closure.type_map,
            layouts: vec![],
            operation_links: vec![],
            symbol_bindings: bindings,
            helper_imports: vec![],
            codec_projections: vec![],
            range_bindings: vec![],
            range_companion: None,
        };
        let draft =
            super::super::super::output_owner::OutputOwner::retain(&types, &projection, owner)
                .unwrap();
        let (types, projection) = draft.read();
        let assembly = prepare_target_types_with_work_v1(
            &request, types, projection, options, validation, owner,
        )
        .unwrap();
        let retained = assembly.read_with_work(owner).unwrap();
        let span = retained.resource.symbol(&expected_target).unwrap();
        let file = retained
            .types
            .rendered
            .files
            .iter()
            .find(|f| f.path == expected_target.artifact)
            .unwrap();
        assert_eq!(file.content, expected_content);
        assert!(
            std::str::from_utf8(
                &file.bytes[span.declaration_start as usize..span.declaration_end as usize]
            )
            .unwrap()
            .starts_with("export type ExactCount=Values.Integer<\"UInt64\">")
        );
        assert!(
            retained
                .types
                .rendered
                .files
                .iter()
                .any(|f| f.path == retained.resource_artifact.path)
        );
        assert!(matches!(
            retained.resource.graph_node(TypeId(7)).unwrap().shape,
            TypeShape::Scalar(ScalarKind::UInt64)
        ));
    });
}
