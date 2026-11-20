use crate::c_support;
use lwy_codegen::semantic::{graph::*, render::c::*, symbol::*};
use std::{error::Error, fs, path::Path};
fn symbol(
    rendered: &RenderedTypes,
    id: u32,
    role: SymbolRole,
    member: Option<&str>,
) -> Result<String, Box<dyn Error>> {
    Ok(rendered
        .symbols
        .iter()
        .find(|s| {
            s.key
                == SymbolKey {
                    ty: TypeId(id),
                    role,
                    member: member.map(String::from),
                }
        })
        .ok_or("missing Range operation")?
        .target
        .name
        .clone())
}
fn value_type(api: &CModuleApi, id: u32) -> Result<String, Box<dyn Error>> {
    let t = api
        .value_types
        .iter()
        .find(|t| t.ty == id)
        .ok_or("missing Range type identity")?;
    Ok(format!(
        "(lwy_value_type){{UINT64_C({}),UINT64_C({})}}",
        t.id, t.revision
    ))
}
pub fn fragment(rendered: &RenderedTypes, json: bool) -> Result<String, Box<dyn Error>> {
    let api = c_module_api(rendered)?;
    let mut rows = String::new();
    for (id, kind, width, signed) in [
        (44, "LWY_NUM_I8", 8, true),
        (45, "LWY_NUM_I16", 16, true),
        (46, "LWY_NUM_I32", 32, true),
        (47, "LWY_NUM_I64", 64, true),
        (48, "LWY_NUM_U8", 8, false),
        (49, "LWY_NUM_U16", 16, false),
        (50, "LWY_NUM_U32", 32, false),
        (51, "LWY_NUM_U64", 64, false),
    ] {
        rows.push_str(&format!(
            "{{{kind},{{{width},{signed}}},{},{},{}}},\n",
            symbol(rendered, id, SymbolRole::Constructor, None)?,
            symbol(rendered, id, SymbolRole::Accessor, None)?,
            value_type(&api, id)?
        ));
    }
    let mut source = include_str!("../../tests/semantic_core/c_support/range-cases.c")
        .replace("@RANGE_ROWS@", &rows);
    source = source
        .replace(
            "@RANGE_ENV_TYPE@",
            if json { ", lwy_json_env *" } else { "" },
        )
        .replace("@RCTX@", if json { "CTX" } else { "opened.context" });
    for (token, id, role, member) in [
        ("RANGE_RECORD", 52, SymbolRole::Constructor, None),
        ("RANGE_FIELD", 52, SymbolRole::Accessor, Some("range")),
        ("RANGE_LIST", 53, SymbolRole::Constructor, None),
        ("RANGE_LIST_READ", 53, SymbolRole::Accessor, None),
        ("RANGE_FUNCTION", 54, SymbolRole::Constructor, None),
        ("RANGE_CALL", 54, SymbolRole::Accessor, None),
    ] {
        source = source.replace(&format!("@{token}@"), &symbol(rendered, id, role, member)?);
    }
    source = source.replace("@RANGE_FUNCTION_TYPE@", &value_type(&api, 54)?);
    source = source.replace("@RANGE_PRESENCE@", &api.presence_type);
    if source.contains('@') {
        return Err("unresolved Range fixture token".into());
    }
    Ok(source)
}
pub fn emit(output: &Path) -> Result<(), Box<dyn Error>> {
    let rendered = render_c(&c_support::ranges(), &c_support::options())?;
    let api = c_module_api(&rendered)?;
    let directory = output.join("pure-range");
    fs::create_dir_all(&directory)?;
    for f in &rendered.files {
        fs::write(directory.join(&f.path), &f.bytes)?;
    }
    let fixture = include_str!("../../tests/semantic_core/c_support/range-consumer.c")
        .replace("@HEADER@", &api.header)
        .replace(
            "@REGISTER@",
            api.registration
                .as_ref()
                .ok_or("missing Range registration")?,
        )
        .replace("@RANGES@", &fragment(&rendered, false)?);
    fs::write(directory.join("consumer.c"), fixture)?;
    let source = &rendered
        .files
        .iter()
        .find(|f| f.kind == ArtifactKind::TargetSource)
        .ok_or("missing Range C source")?
        .path;
    let cmake = include_str!("../../tests/semantic_core/c_support/range-CMakeLists.txt")
        .replace("@SOURCE@", source);
    fs::write(directory.join("CMakeLists.txt"), cmake)?;
    Ok(())
}
