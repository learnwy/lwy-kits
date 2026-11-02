//! Real C type/frame/schema artifacts; body/export implementation remains with P8.
use super::symbols::{name, symbol, tag};
use super::{contract, metadata, model::*, output, search};
use crate::semantic::native_declarations::admission::{mapped, unit};
use crate::semantic::{
    graph::*,
    native_declarations::*,
    request::*,
    symbol::*,
    target_resource::{SourceTargetWorkV1, prepare_structural_target_type_view_with_work_v1},
    validate::RenderValidationContext,
};
use CNativeDeclarationErrorV1 as E;
use std::fmt::Write;
/// Render actual structural types/schema builders/native prototypes under the original owner.
/// H declarations are permitted; this function neither emits bodies nor issues Source authority.
pub fn render_c_source_types(
    request: &TypeEmissionRequest,
    declarations: &CSourceDeclarations,
    options: &CSourceRenderOptions<'_, '_, '_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CSourceTypes, E> {
    let result = render_inner(request, declarations, options, validation, owner);
    owner.poll().map_err(mapped)?;
    result
}
fn render_inner(
    request: &TypeEmissionRequest,
    declarations: &CSourceDeclarations,
    options: &CSourceRenderOptions<'_, '_, '_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CSourceTypes, E> {
    owner.check(request, None).map_err(mapped)?;
    let view = prepare_structural_target_type_view_with_work_v1(
        request,
        options.structural,
        validation,
        owner,
    )
    .map_err(mapped)?;
    drop(view);
    contract::validate(declarations, options, owner)?;
    let identity = owner.bind_identity().map_err(mapped)?;
    let digest = &options.helpers.requirements.key_inventory.0;
    let mut image = 0u64;
    for b in digest.bytes().take(16) {
        unit(owner)?;
        image = image * 16 + u64::from(if b <= b'9' { b - b'0' } else { b - b'a' + 10 });
    }
    if image == 0 {
        return Err(E::SourceAssociationMismatch);
    }
    let header = format!("lsc_{digest}.source-types.h");
    let source = format!("lsc_{digest}.source-types.c");
    let expected = options.helpers.native.expected();
    let mut api = CSourceModuleApiV1 {
        schema: "lwy.c.source-module.v1".into(),
        input_identity: declarations.input_identity.clone(),
        key_inventory: options.helpers.requirements.key_inventory.clone(),
        native_resource: expected.original.artifacts[0].content.clone(),
        package_payload: expected.original.build.package_payload.clone(),
        profile: expected.original.build.profile.clone(),
        header: header.clone(),
        source: source.clone(),
        header_content: Digest(String::new()),
        source_content: Digest(String::new()),
        symbols: vec![],
        native: vec![],
        types: vec![],
    };
    owner
        .admit_items((declarations.keys.len() + declarations.types.len()) as u64)
        .map_err(mapped)?;
    api.symbols
        .try_reserve_exact(declarations.keys.len())
        .map_err(|_| E::Limit)?;
    api.types
        .try_reserve_exact(declarations.types.len())
        .map_err(|_| E::Limit)?;
    for row in &declarations.keys {
        unit(owner)?;
        let role = if search::find(&declarations.types, owner, |t, w| {
            search::key(t.shape, row.key, w)
        })?
        .is_some()
        {
            CSourceSymbolRoleV1::ValueType
        } else if search::find(&declarations.frames, owner, |f, w| {
            search::key(f.frame_layout, row.key, w)
        })?
        .is_some()
        {
            CSourceSymbolRoleV1::ControlLayout
        } else if search::find(&declarations.frames, owner, |f, w| {
            Ok(search::key(f.entry, row.key, w)? || search::key(f.resume, row.key, w)?)
        })?
        .is_some()
        {
            CSourceSymbolRoleV1::CallbackType
        } else {
            CSourceSymbolRoleV1::KeyType
        };
        api.symbols.push(CSourceSymbol {
            key: row.key,
            role,
            target: symbol(name(image, tag(row.key.category), row.key.id), &header),
        });
    }
    for t in &declarations.types {
        unit(owner)?;
        api.types.push(CSourceTypeSymbols {
            ty: t.ty,
            value: symbol(name(image, 's', t.shape.id), &header),
            schema: symbol(name(image, 'b', t.shape.id), &header),
        });
    }
    // Collect by fixed ASCII catalogue order without candidate-driven symbol construction.
    let mut native_functions = Vec::new();
    let mut native_callbacks = Vec::new();
    let mut native_types = Vec::new();
    for id in FunctionId::ALL {
        unit(owner)?;
        if search::find(&options.helpers.requirements.uses, owner, |u, w| {
            search::scalar(u.function, *id, w)
        })?
        .is_some()
        {
            native_functions.push(options.helpers.native.function(
                *id,
                options.helpers.requirements,
                owner,
            )?);
        }
    }
    for id in &options.helpers.requirements.callbacks {
        native_callbacks.push(options.helpers.native.callback(
            *id,
            options.helpers.requirements,
            owner,
        )?);
    }
    for id in &options.helpers.requirements.data_types {
        native_types.push(options.helpers.native.type_declaration(
            *id,
            options.helpers.requirements,
            owner,
        )?);
    }
    let mut native_ids: Vec<&str> = native_functions
        .iter()
        .map(|r| r.id.spelling())
        .chain(native_callbacks.iter().map(|r| r.id.spelling()))
        .chain(native_types.iter().map(|r| r.id.spelling()))
        .collect();
    // Fixed catalogue strings only; insertion comparisons are charged on the original owner.
    for i in 1..native_ids.len() {
        let mut at = i;
        while at > 0
            && owner
                .compare_bytes(native_ids[at - 1].as_bytes(), native_ids[at].as_bytes())
                .map_err(mapped)?
                .is_gt()
        {
            native_ids.swap(at - 1, at);
            at -= 1;
        }
    }
    for (i, id) in native_ids.iter().enumerate() {
        unit(owner)?;
        api.native.push(CSourceNativeProjection {
            native_id: (*id).into(),
            target: symbol(
                name(image, 'a', u32::try_from(i + 1).map_err(|_| E::Limit)?),
                &header,
            ),
        });
    }
    let header_bytes = output::bytes(owner, |out| {
        writeln!(
            out,
            "/* C36 structural declarations. No generated behavior or Source authority. */\n#ifndef LSC_{image:016X}_SOURCE_TYPES\n#define LSC_{image:016X}_SOURCE_TYPES"
        )?;
        for h in HeaderId::ALL {
            writeln!(out, "#include <{}>", h.include())?;
        }
        writeln!(
            out,
            "_Static_assert(LWY_SOURCE_COMPOSITION_REVISION == 1u && LWY_VALUE_COMPOSITION_ABI_REVISION == 1u, \"C36 composition ABI\");"
        )?;
        for projection in &api.native {
            let function = out.checked(|w| {
                search::find(&native_functions, w, |f, w| {
                    search::text(f.id.spelling(), &projection.native_id, w)
                })
            })?;
            let callback = if function.is_none() {
                out.checked(|w| {
                    search::find(&native_callbacks, w, |c, w| {
                        search::text(c.id.spelling(), &projection.native_id, w)
                    })
                })?
            } else {
                None
            };
            if let Some(p) = function
                .map(|f| &f.prototype)
                .or_else(|| callback.map(|c| &c.prototype))
            {
                out.write_str("typedef ")?;
                output::prototype(p, &projection.target.name, out)?;
                out.write_str(";\n")?;
            } else {
                let nominal = out
                    .checked(|w| {
                        search::find(&native_types, w, |t, w| {
                            search::text(t.id.spelling(), &projection.native_id, w)
                        })
                    })?
                    .expect("selected finite native type");
                writeln!(
                    out,
                    "typedef {} {};",
                    nominal.id.spelling(),
                    projection.target.name
                )?;
            }
        }
        for s in &api.symbols {
            out.checked(unit)?;
            if s.role == CSourceSymbolRoleV1::KeyType {
                writeln!(out, "typedef lwy_call_key {};", s.target.name)?;
            }
        }
        for (t, logical) in api.types.iter().zip(&declarations.types) {
            out.checked(unit)?;
            writeln!(
                out,
                "typedef struct {{ lwy_value handle; }} {};",
                t.value.name
            )?;
            writeln!(
                out,
                "{} {}(void);",
                if logical.signature.is_some() {
                    "lwy_value_link_schema"
                } else {
                    "lwy_value_work_schema_v1"
                },
                t.schema.name
            )?;
        }
        for f in &declarations.frames {
            out.checked(unit)?;
            let layout = name(image, 'l', f.frame_layout.id);
            writeln!(out, "typedef struct {{")?;
            for field in &f.fields {
                out.checked(unit)?;
                writeln!(
                    out,
                    "    {} f_{}[{}];",
                    match field.kind {
                        CControlFieldKind::U32 => "uint32_t",
                        CControlFieldKind::U64 => "uint64_t",
                        CControlFieldKind::SlotLocator => "lwy_call_slot",
                        CControlFieldKind::PendingLocator => "lwy_call_pending",
                        CControlFieldKind::RegionLocator => "lwy_call_region",
                        CControlFieldKind::GroupLocator => "lwy_call_group",
                    },
                    field.id,
                    field.length
                )?;
            }
            writeln!(
                out,
                "}} {layout};\n_Static_assert(_Alignof({layout}) <= _Alignof(max_align_t), \"C36 frame alignment\");"
            )?;
            // Typedefs describe P8's exact callback ABI. No conflicting external/static body declaration.
            writeln!(
                out,
                "typedef void (*{})(lwy_call_context);\ntypedef void (*{})(lwy_call_context);",
                name(image, 'c', f.entry.id),
                name(image, 'c', f.resume.id)
            )?;
        }
        writeln!(out, "#endif")
    })?;
    let source_bytes = output::bytes(owner, |out| {
        writeln!(out, "#include \"{header}\"")?;
        for (t, d) in api.types.iter().zip(&declarations.types) {
            out.checked(unit)?;
            if let Some(signature) = d.signature {
                writeln!(out, "lwy_value_link_schema {}(void) {{", t.schema.name)?;
                if !d.widen_to.is_empty() {
                    writeln!(out, "    static const lwy_value_type widen[] = {{")?;
                    for target in &d.widen_to {
                        let dst = out
                            .checked(|w| {
                                search::find(&declarations.types, w, |x, w| {
                                    search::scalar(x.ty, *target, w)
                                })
                            })?
                            .expect("checked widen target");
                        writeln!(out, "        {{{}u, {}u}},", dst.value_id, dst.revision)?;
                    }
                    writeln!(out, "    }};")?;
                }
                let rev = out
                    .checked(|w| {
                        search::find(&declarations.keys, w, |k, w| {
                            search::key(k.key, signature, w)
                        })
                    })?
                    .expect("checked key")
                    .native_revision;
                writeln!(
                    out,
                    "    return (lwy_value_link_schema){{.type={{{}u,{}u}},.contract={{{image}u,{}u,{rev}u}},.widen_to={},.widen_count={}u}};\n}}",
                    d.value_id,
                    d.revision,
                    signature.id,
                    if d.widen_to.is_empty() {
                        "NULL"
                    } else {
                        "widen"
                    },
                    d.widen_to.len()
                )?;
            } else {
                let node = out.checked(|w| contract::node(t.ty, w))?;
                writeln!(
                    out,
                    "lwy_value_work_schema_v1 {}(void) {{\n    lwy_value_work_schema_v1 result = {{0}};\n    result.schema.type = (lwy_value_type){{{}u,{}u}};",
                    t.schema.name, d.value_id, d.revision
                )?;
                if matches!(node.shape, TypeShape::Scalar(ScalarKind::String)) {
                    writeln!(
                        out,
                        "    result.schema.kind = LWY_VALUE_LEAF;\n    result.port = lwy_text_string_leaf_work_port_v1();\n    result.schema.leaf = result.port.legacy;"
                    )?;
                } else {
                    writeln!(out, "    result.schema.kind = LWY_VALUE_BOOL;")?;
                }
                writeln!(out, "    return result;\n}}")?;
            }
        }
        Ok(())
    })?;
    api.header_content = owner.digest(&header_bytes).map_err(mapped)?;
    api.source_content = owner.digest(&source_bytes).map_err(mapped)?;
    let manifest = metadata::encode(&api, owner)?;
    let mut files = Vec::new();
    let mut total = 0u64;
    for (path, kind, bytes, media) in [
        (header, ArtifactKind::Header, header_bytes, "text/x-c"),
        (source, ArtifactKind::TargetSource, source_bytes, "text/x-c"),
        (
            format!("lsc_{digest}.c-source-api.json"),
            ArtifactKind::Manifest,
            manifest,
            "application/json",
        ),
    ] {
        total = total.checked_add(bytes.len() as u64).ok_or(E::Limit)?;
        if total > request.limits.artifact_bytes || request.limits.artifact_files < 3 {
            return Err(E::Limit);
        }
        let content = owner.digest(&bytes).map_err(mapped)?;
        files.push(ArtifactFile {
            path,
            kind,
            bytes,
            content,
            media_type: media.into(),
            origin_ids: vec![],
        });
    }
    options
        .helpers
        .native
        .check(options.helpers.requirements, owner)?;
    owner.poll().map_err(mapped)?;
    Ok(CSourceTypes {
        files,
        api,
        identity,
    })
}
