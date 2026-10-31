#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::{graph::*, target_resource::*, target_types::*};
use lwy_codegen::semantic::{request::*, symbol::*};
use support::*;

#[test]
fn fresh_reader_owns_request_maps_after_original_owners_are_dropped() {
    let (resource, admission, bundle) = {
        let (request, types, projection) = fixture(Some(-1));
        let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
        let admission = admission(&resource, projection.binding, request.limits);
        (resource, admission, Bundle(types.rendered.files))
    };
    let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
    assert_eq!(
        reader.resolve(&TargetTypeRefV1::Graph(TypeId(17))).unwrap(),
        DefinitionIdV1(0)
    );
    assert_eq!(
        reader.graph_node(TypeId(17)).unwrap().shape,
        TypeShape::Scalar(ScalarKind::Bool)
    );
    let operation = reader
        .operation(
            &admission.expected_binding,
            TypeId(17),
            ValueOperationRoleV1::Make,
            None,
            None,
        )
        .unwrap();
    assert_eq!(
        reader.symbol(&operation.target).unwrap().target.name,
        "makeValue"
    );
    assert_eq!(
        reader.artifact(&operation.target.artifact).unwrap().bytes,
        bundle.0[0].bytes.len() as u64
    );
    assert_eq!(reader.binding(), &admission.expected_binding);
}
#[test]
fn absent_lookup_is_missing_reference_and_a_different_binding_is_request_mismatch() {
    let (request, types, projection) = fixture(None);
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let mut admission = admission(&resource, projection.binding, request.limits);
    let reader =
        read_target_type_resource_v1(&resource.bytes, &admission, &Bundle(types.rendered.files))
            .unwrap();
    assert_eq!(
        reader.graph_node(TypeId(0)).unwrap_err(),
        TargetResourceReadErrorV1::MissingReference
    );
    admission.expected_binding.request.generation += 1;
    assert_eq!(
        reader
            .operation(
                &admission.expected_binding,
                TypeId(17),
                ValueOperationRoleV1::Make,
                None,
                None
            )
            .unwrap_err(),
        TargetResourceReadErrorV1::RequestMismatch
    );
}
#[test]
fn renumbered_request_has_its_own_map_and_rejects_the_old_resource() {
    let (request, types, projection) = fixture(None);
    let old = target_type_resource_v1(&request, &types, &projection).unwrap();
    let (mut request, mut types, mut projection) = fixture(None);
    request.graph.nodes[0].id = TypeId(2);
    request.graph.roots[0] = TypeId(2);
    types.rendered.symbols[0].key.ty = TypeId(2);
    types.api.operations[0].type_id = TypeId(2);
    types.api.operations[0].signature.returns = TargetTypeRefV1::Graph(TypeId(2));
    projection.definitions[0].body = DefinitionBodyV1::RequestNode { type_id: TypeId(2) };
    projection.type_map[0].type_id = TypeId(2);
    projection.binding.request.generation += 1;
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits);
    let bundle = Bundle(types.rendered.files);
    let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
    assert_eq!(
        reader.graph_node(TypeId(2)).unwrap().shape,
        TypeShape::Scalar(ScalarKind::Bool)
    );
    let mut old_admission = admission.clone();
    old_admission.resource.content = old.content.clone();
    old_admission.resource.bytes = old.bytes.len() as u64;
    assert!(matches!(
        read_target_type_resource_v1(&old.bytes, &old_admission, &bundle),
        Err(TargetResourceReadErrorV1::RequestMismatch)
    ));
}

#[test]
fn named_alias_and_generic_declaration_metadata_are_available_to_a_fresh_reader() {
    let (mut request, mut types, mut projection) = fixture(None);
    let alias = symbol("BooleanAlias", DeclarationKind::Alias);
    let origin = OriginEntry {
        id: OriginId(2),
        source: None,
        parents: vec![OriginId(1)],
        transform: OriginTransform::Synthetic,
        symbol: Some(alias.clone()),
        instance: None,
        helper: None,
    };
    request.origins.entries.push(origin.clone());
    types.rendered.origins.entries.push(origin);
    request.module_names.push(ModuleName {
        module: alias.module.clone(),
        target: vec!["fixture".into()],
    });
    request.graph.aliases.push(TypeAlias {
        symbol: alias.clone(),
        target: TypeId(17),
        visibility: Visibility::Public,
        origin: OriginId(2),
    });
    projection.declarations.push(DeclarationBindingV1 {
        symbol: alias.clone(),
        origin: OriginId(2),
        body: DeclarationBodyV1::Type {
            type_parameters: vec![],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
        },
    });
    let file = &mut types.rendered.files[0];
    let start = file.bytes.len() as u64;
    file.bytes
        .extend_from_slice(b"type BooleanAlias = Value;\n");
    file.content = digest(&file.bytes);
    file.origin_ids.push(OriginId(2));
    let target = EmittedSymbol {
        module: vec!["fixture".into()],
        name: "BooleanAlias".into(),
        artifact: file.path.clone(),
    };
    projection.symbol_bindings.push(SymbolBindingV1 {
        target: target.clone(),
        declaration_start: start,
        declaration_end: file.bytes.len() as u64,
        origin: OriginId(2),
        helpers: vec![],
    });
    types.rendered.alias_symbols.push(AliasSymbol {
        symbol: alias.clone(),
        target: TypeId(17),
        emitted: target,
    });
    projection.symbol_bindings.sort_by(|a, b| {
        (&a.target.artifact, &a.target.module, &a.target.name).cmp(&(
            &b.target.artifact,
            &b.target.module,
            &b.target.name,
        ))
    });
    projection.operation_links[0].symbol = projection
        .symbol_bindings
        .iter()
        .position(|binding| binding.target == types.api.operations[0].target)
        .unwrap() as u32;
    let resource = target_type_resource_v1(&request, &types, &projection).unwrap();
    let admission = admission(&resource, projection.binding, request.limits.clone());
    let bundle = Bundle(types.rendered.files);
    drop(request);
    drop(types.api);
    let reader = read_target_type_resource_v1(&resource.bytes, &admission, &bundle).unwrap();
    let resolved = reader.alias(&alias).unwrap();
    assert_eq!(resolved.target, TypeId(17));
    assert_eq!(
        reader
            .resolve(&TargetTypeRefV1::Graph(resolved.target))
            .unwrap(),
        DefinitionIdV1(0)
    );
    assert_eq!(reader.declaration(&alias).unwrap().symbol, alias);
    assert_eq!(
        reader.symbol(&resolved.emitted).unwrap().origin,
        OriginId(2)
    );
}
