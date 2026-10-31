use super::*;
use lwy_codegen::semantic::{codec_plan::*, range_protocol::*};
pub fn portable_range_fixture() -> (
    TypeEmissionRequest,
    TargetTypesV1,
    TargetResourceProjectionV1,
) {
    let (mut request, mut types, mut projection, range, integers) = range_fixture();
    let identity = CodecIdentity {
        edition: "L1".into(),
        package: "lwy.std.l1".into(),
        module: "std.numbers.range".into(),
        root_type: "Range<UInt8>".into(),
        profile: CodecProfile::PortableJsonV1,
        schema_version: 1,
    };
    request.codecs.push(CodecRequest {
        root: TypeId(17),
        identity: identity.clone(),
        newtype_conversions: vec![],
    });
    let validation = lwy_codegen::semantic::validate::RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let context = RangeValidationContextV1 {
        validation: &validation,
        range_declaration: &range,
        integer_declarations: &integers,
        approved_bindings: &projection.range_bindings,
    };
    projection.codec_projections = validate_range_request_v1(&request, &context)
        .unwrap()
        .codec_projections()
        .to_vec();
    let mut api = range_module_api_v1(&types.rendered).unwrap();
    let helper = types.rendered.helper_requirements[0].clone();
    for (role, name) in [
        (RangeOperationRoleV1::CodecDerive, "rangeDerive"),
        (RangeOperationRoleV1::CodecFromJson, "rangeFromJson"),
        (RangeOperationRoleV1::CodecToJson, "rangeToJson"),
    ] {
        let file = &mut types.rendered.files[0];
        let start = file.bytes.len() as u64;
        file.bytes
            .extend_from_slice(format!("function {name}() {{ return false; }}\n").as_bytes());
        file.content = digest(&file.bytes);
        let target = EmittedSymbol {
            module: vec!["fixture".into()],
            name: name.into(),
            artifact: file.path.clone(),
        };
        projection.symbol_bindings.push(SymbolBindingV1 {
            target: target.clone(),
            declaration_start: start,
            declaration_end: file.bytes.len() as u64,
            origin: OriginId(1),
            helpers: projection
                .helper_imports
                .iter()
                .map(|import| import.key.clone())
                .collect(),
        });
        api.ranges[0].operations.push(RangeOperationV1 {
            role,
            codec_identity: Some(identity.clone()),
            target,
            helper_requirements: vec![helper.clone()],
        });
    }
    for (role, name) in [
        (SymbolRole::CodecDecode, "codecDecode"),
        (SymbolRole::CodecEncode, "codecEncode"),
        (SymbolRole::CodecIdentity, "codecIdentity"),
        (SymbolRole::CodecSchema, "codecSchema"),
    ] {
        let file = &mut types.rendered.files[0];
        let start = file.bytes.len() as u64;
        file.bytes
            .extend_from_slice(format!("function {name}() {{ return false; }}\n").as_bytes());
        file.content = digest(&file.bytes);
        let target = EmittedSymbol {
            module: vec!["fixture".into()],
            name: name.into(),
            artifact: file.path.clone(),
        };
        projection.symbol_bindings.push(SymbolBindingV1 {
            target: target.clone(),
            declaration_start: start,
            declaration_end: file.bytes.len() as u64,
            origin: OriginId(1),
            helpers: projection
                .helper_imports
                .iter()
                .map(|import| import.key.clone())
                .collect(),
        });
        types.rendered.symbols.push(TypeSymbol {
            key: SymbolKey {
                ty: TypeId(17),
                role,
                member: None,
            },
            target,
        });
    }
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
    let path = projection.range_companion.as_ref().unwrap();
    let artifact = range_module_artifact_v1(&api, path, &request.limits).unwrap();
    let old = types
        .rendered
        .files
        .iter_mut()
        .find(|file| &file.path == path)
        .unwrap();
    *old = artifact;
    (request, types, projection)
}
