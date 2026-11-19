//! Synthetic public-API producer for the explicit relocated C17 consumer recipe.
#[path = "../tests/semantic_core/support/mod.rs"]
mod support;
#[path = "../tests/semantic_core/c_support/mod.rs"]
mod c_support;
#[path = "c-consumer/closures.rs"]
mod closures;
#[path = "c-consumer/ranges.rs"]
mod range_consumer;
use lwy_codegen::semantic::{graph::*, render::c::*, symbol::*};
use std::{error::Error, fs, path::PathBuf};
fn main() -> Result<(), Box<dyn Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory required")?,
    );
    fs::create_dir_all(&output)?;
    let (request, options) = c_support::native();
    let rendered = render_c(&request, &options)?;
    let api = c_module_api(&rendered)?;
    let mut fixture = include_str!("../tests/semantic_core/c_support/consumer.c")
        .replace("@HEADER@", &api.header)
        .replace(
            "@REGISTER@",
            api.registration.as_ref().ok_or("missing registration")?,
        );
    let mut cases = include_str!("../tests/semantic_core/c_support/codec-cases.c").to_owned();
    let mut matrix = String::new();
    for (root, index, value, expected, negative) in [
        (
            19,
            6,
            "string_map",
            r#"{"s":"18446744073709551615"}"#,
            Some(r#"{"s":"1","s":"2"}"#),
        ),
        (
            20,
            7,
            "entry_map",
            r#"[[7,"s"]]"#,
            Some(r#"[[7,"a"],[7,"b"]]"#),
        ),
        (21, 8, "set", r#"["s"]"#, Some(r#"["s","s"]"#)),
        (
            22,
            9,
            "tuple",
            r#"["18446744073709551615","s"]"#,
            Some(r#"[]"#),
        ),
        (
            23,
            10,
            "option",
            r#"{"case":"some","value":"s"}"#,
            Some(r#"{"case":"unknown"}"#),
        ),
        (
            24,
            11,
            "presence",
            r#"{"case":"present","value":"s"}"#,
            None,
        ),
        (
            25,
            12,
            "result",
            r#"{"case":"ok","value":"18446744073709551615"}"#,
            None,
        ),
        (26, 13, "denied", r#"{"case":"denied"}"#, None),
    ] {
        let b = api
            .codec_bundles
            .iter()
            .find(|b| b.root == root)
            .ok_or("missing matrix bundle")?;
        let name = |role| {
            rendered
                .symbols
                .iter()
                .find(|s| s.key.ty == TypeId(root) && s.key.role == role)
                .unwrap()
                .target
                .name
                .clone()
        };
        let init = name(SymbolRole::CodecSchema);
        let encode = name(SymbolRole::CodecEncode);
        let decode = name(SymbolRole::CodecDecode);
        let bundle = &b.bundle_type;
        let close = &b.close;
        let expected = serde_json::to_string(expected)?;
        matrix.push_str(&format!("{{{bundle} b={{0}};lwy_json_begin(&json,limits());assert({init}(&json,&b,{index},NULL,0)==LWY_JSON_OK);assert({encode}(&json,&b,{value},&encoded)==LWY_JSON_OK);exact(encoded,{expected});lwy_value roundtrip={{0}};assert({decode}(&json,&b,(lwy_text_view){{encoded.data,encoded.size}},&roundtrip)==LWY_JSON_OK);hold(roundtrip);lwy_value_equality equal=lwy_value_equal(opened.context,{value},roundtrip);assert(equal.status==LWY_VALUE_OK && equal.equal);lwy_text_buffer_release(&text,&encoded);"));
        if let Some(negative) = negative {
            let bad = serde_json::to_string(negative)?;
            matrix.push_str(&format!("lwy_value rejected={{0}};assert({decode}(&json,&b,text_view({bad}),&rejected)!=LWY_JSON_OK && rejected.owner==0);"));
        }
        matrix.push_str(&format!("{close}(&json,&b);}}\n"));
    }
    cases = cases.replace("@MATRIX_TESTS@", &matrix);
    fixture = fixture.replace("@EXTRA_CODECS@", &cases);
    let numeric_cases = [
        (32, "LWY_NUM_I8", "7"),
        (33, "LWY_NUM_I16", "7"),
        (18, "LWY_NUM_I32", "7"),
        (34, "LWY_NUM_I64", "7"),
        (35, "LWY_NUM_U8", "7"),
        (36, "LWY_NUM_U16", "7"),
        (37, "LWY_NUM_U32", "7"),
        (4, "LWY_NUM_U64", "7"),
        (38, "LWY_NUM_F32", "UINT64_C(0x3f800000)"),
        (17, "LWY_NUM_F64", "UINT64_C(0x3ff0000000000000)"),
        (39, "LWY_NUM_BIGINT", "0"),
        (1, "LWY_NUM_DECIMAL", "0"),
    ];
    let mut numeric = String::new();
    for (id, kind, bits) in numeric_cases {
        let make = rendered
            .symbols
            .iter()
            .find(|s| s.key.ty == TypeId(id) && s.key.role == SymbolRole::Constructor)
            .unwrap();
        let view = rendered
            .symbols
            .iter()
            .find(|s| s.key.ty == TypeId(id) && s.key.role == SymbolRole::Accessor)
            .unwrap();
        let input = if kind == "LWY_NUM_BIGINT" {
            format!(
                "(lwy_num_value){{.kind={kind},.value.big={{.limbs=(const uint32_t[]){{7}},.count=1}}}}"
            )
        } else if kind == "LWY_NUM_DECIMAL" {
            format!(
                "(lwy_num_value){{.kind={kind},.value.decimal={{.coefficient={{.limbs=(const uint32_t[]){{7}},.count=1}},.scale=0}}}}"
            )
        } else {
            format!("(lwy_num_value){{.kind={kind},.value.bits={bits}}}")
        };
        let property = if kind == "LWY_NUM_BIGINT" {
            "native.value.big.count==1 && native.value.big.limbs[0]==7".into()
        } else if kind == "LWY_NUM_DECIMAL" {
            "native.value.decimal.scale==0 && native.value.decimal.coefficient.count==1 && native.value.decimal.coefficient.limbs[0]==7".into()
        } else {
            format!("native.value.bits=={bits}")
        };
        numeric.push_str(&format!("{{lwy_value value={{0}};NUM({}(CTX,&numbers,{input},&value));hold(value);lwy_num_value native;NUM({}(CTX,&numbers,value,&native));assert(native.kind=={kind} && ({property}));}}\n",make.target.name,view.target.name));
    }
    fixture = fixture.replace("@NUMERIC_CASES@", &numeric);
    let names = [
        ("MAP_STRING", 19, SymbolRole::Constructor, None),
        ("MAP_ENTRY", 20, SymbolRole::Constructor, None),
        ("SET", 21, SymbolRole::Constructor, None),
        ("TUPLE", 22, SymbolRole::Constructor, None),
        ("OPTION", 23, SymbolRole::Constructor, None),
        ("PRESENCE", 24, SymbolRole::Constructor, None),
        ("RESULT", 25, SymbolRole::Constructor, None),
        ("OUTCOME", 26, SymbolRole::Constructor, None),
        ("CODEC_VALUE", 28, SymbolRole::Constructor, None),
        ("CODEC_OPEN", 28, SymbolRole::CodecSchema, None),
        ("FLOAT_VIEW", 17, SymbolRole::Accessor, None),
        ("DECIMAL", 1, SymbolRole::Constructor, None),
        ("U64", 4, SymbolRole::Constructor, None),
        ("I32", 18, SymbolRole::Constructor, None),
        ("STRING", 5, SymbolRole::Constructor, None),
        ("SCALAR", 16, SymbolRole::Constructor, None),
        ("BYTES", 14, SymbolRole::Constructor, None),
        ("REGEX", 13, SymbolRole::Constructor, None),
        ("DURATION", 15, SymbolRole::Constructor, None),
        ("FLOAT", 17, SymbolRole::Constructor, None),
        ("NULLABLE", 6, SymbolRole::Constructor, None),
        ("PATCH", 8, SymbolRole::Constructor, None),
        ("PATCH_NAME", 8, SymbolRole::Accessor, Some("name")),
        ("ARRAY0", 9, SymbolRole::Constructor, None),
        ("NEVER_ARRAY0", 30, SymbolRole::Constructor, None),
        ("TREE_LEAF", 2, SymbolRole::Constructor, Some("leaf")),
        ("TREE_BRANCH", 2, SymbolRole::Constructor, Some("branch")),
        ("TREE_READ", 2, SymbolRole::Accessor, Some("leaf")),
        ("TREE_LIST", 3, SymbolRole::Constructor, None),
        ("TREE_CLONE", 2, SymbolRole::Clone, None),
        ("BOOL", 10, SymbolRole::Constructor, None),
        ("LEGACY", 11, SymbolRole::Constructor, None),
        ("CALLABLE", 27, SymbolRole::Constructor, None),
    ];
    for (label, id, role, member) in names {
        let s = rendered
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
            .ok_or("missing symbol")?;
        fixture = fixture.replace(&format!("@{label}@"), &s.target.name);
    }
    for (label, root) in [("TREE", 2), ("PATCH", 8), ("LEGACY", 11), ("PRIVATE", 12)] {
        let b = api
            .codec_bundles
            .iter()
            .find(|b| b.root == root)
            .ok_or("missing bundle")?;
        fixture = fixture
            .replace(&format!("@{label}_BUNDLE@"), &b.bundle_type)
            .replace(&format!("@{label}_CLOSE@"), &b.close);
        for (suffix, role) in [
            ("OPEN", SymbolRole::CodecSchema),
            ("ENCODE", SymbolRole::CodecEncode),
            ("DECODE", SymbolRole::CodecDecode),
        ] {
            let s = rendered
                .symbols
                .iter()
                .find(|s| s.key.ty == TypeId(root) && s.key.role == role)
                .ok_or("missing codec symbol")?;
            fixture = fixture.replace(&format!("@{label}_{suffix}@"), &s.target.name);
        }
    }
    fixture = fixture.replace(
        "@TREE_PAYLOAD@",
        &format!(
            "{}_payload",
            rendered
                .symbols
                .iter()
                .find(|s| s.key.ty == TypeId(2)
                    && s.key.role == SymbolRole::Accessor
                    && s.key.member.as_deref() == Some("leaf"))
                .unwrap()
                .target
                .name
        ),
    );
    for (token, id) in [
        ("FUNCTION_TYPE", 27),
        ("I32_TYPE", 18),
        ("U64_TYPE", 4),
        ("REGEX_TYPE", 13),
    ] {
        let t = api
            .value_types
            .iter()
            .find(|t| t.ty == id)
            .ok_or("missing native type identity")?;
        fixture = fixture.replace(
            &format!("@{token}@"),
            &format!(
                "(lwy_value_type){{UINT64_C({}),UINT64_C({})}}",
                t.id, t.revision
            ),
        );
    }
    let export = api
        .native_exports
        .iter()
        .find(|e| e.name == "consume_values")
        .ok_or("native declaration missing")?;
    fixture = fixture.replace("@VALIDATE_EXPORT@", &export.validate);
    fixture = fixture.replace("@RANGES@", &range_consumer::fragment(&rendered, true)?);
    if fixture.contains('@') {
        return Err("unresolved native fixture token".into());
    }
    for f in &rendered.files {
        fs::write(output.join(&f.path), &f.bytes)?;
    }
    fs::write(output.join("consumer.c"), fixture)?;
    let cmake = include_str!("../tests/semantic_core/c_support/CMakeLists.txt").replace(
        "@SOURCE@",
        rendered
            .files
            .iter()
            .find(|f| f.kind == ArtifactKind::TargetSource)
            .ok_or("source missing")?
            .path
            .as_str(),
    );
    fs::write(output.join("CMakeLists.txt"), cmake)?;
    closures::emit(&output)?;
    range_consumer::emit(&output)?;
    Ok(())
}
