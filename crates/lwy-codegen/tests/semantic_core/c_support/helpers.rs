#![allow(dead_code)]
use crate::support::*;
use lwy_codegen::semantic::{graph::*, render::c::*, request::*};
const INPUT: &str = "3a0a089453f1b7a7b3063fd2f04d8d2bde138aab4d953c907e46a12b022518b1";
pub fn c_abi() -> RenderAbiContract {
    let mut a = abi();
    a.id = "synthetic.c17.opaque".into();
    a.target_triple = "aarch64-apple-darwin".into();
    a
}
fn native_type(name: &str) -> DeclType {
    DeclType::Named {
        symbol: symbol(name, DeclarationKind::BuiltinType),
        args: vec![],
    }
}
fn binding(api: CHelperApi, entry: &str, table: &[(&str, &[&str], &str)]) -> CHelperBinding {
    let revision = Revision {
        component: format!("synthetic.C.{api:?}"),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest(
            if api == CHelperApi::NumericRange {
                "bccd28ad6aeb94dd0532d266d5dbc10afa5db8efa48f644bbf9dffdc1e34a753"
            } else {
                INPUT
            }
            .into(),
        ),
    };
    let contract = HelperContract {
        id: revision.component.clone(),
        revision: revision.clone(),
        public_entry: entry.into(),
        algorithm_revision: revision,
        data_revisions: vec![],
        catalogue_leaves: vec!["synthetic/C17".into()],
        transitive: vec![],
        symbols: table
            .iter()
            .map(|(id, args, result)| HelperSymbol {
                id: (*id).into(),
                abi: Some(c_abi()),
                signature: DeclSignature {
                    parameters: args
                        .iter()
                        .enumerate()
                        .map(|(i, t)| ParameterDecl {
                            name: format!("arg{i}"),
                            ty: native_type(t),
                            ownership: Ownership::Borrow,
                        })
                        .collect(),
                    returns: native_type(result),
                    ..signature()
                },
            })
            .collect(),
    };
    CHelperBinding { api, contract }
}
pub fn helpers() -> Vec<CHelperBinding> {
    vec![
        binding(
            CHelperApi::NumericRange,
            "lwy-numeric/range.h",
            &[
                ("lwy_numeric_range_port_v1", &["num_kind"], "leaf_port"),
                (
                    "lwy_numeric_range_pack_v1",
                    &[
                        "context_ptr",
                        "num_arena_ptr",
                        "value_type",
                        "num_kind",
                        "num_range",
                        "value_ptr",
                    ],
                    "numeric_value_status",
                ),
                (
                    "lwy_numeric_range_view_v1",
                    &[
                        "context_ptr",
                        "num_arena_ptr",
                        "value",
                        "value_type",
                        "num_kind",
                        "num_range_ptr",
                    ],
                    "numeric_value_status",
                ),
            ],
        ),
        binding(
            CHelperApi::Value,
            "lwy-app/value.h",
            &[
                (
                    "lwy_value_leaf_view",
                    &[
                        "context_ptr",
                        "value",
                        "value_type",
                        "bytes_ptr_ptr",
                        "size_ptr",
                    ],
                    "value_status",
                ),
                (
                    "lwy_value_call",
                    &[
                        "context_ptr",
                        "value",
                        "value_type",
                        "value_const_ptr",
                        "size",
                    ],
                    "value_result",
                ),
                (
                    "lwy_value_types_add",
                    &["context_ptr", "schema_const_ptr", "size"],
                    "value_status",
                ),
                (
                    "lwy_value_check",
                    &["context_ptr", "value", "value_type"],
                    "value_status",
                ),
                (
                    "lwy_value_retain",
                    &["context_ptr", "value"],
                    "value_result",
                ),
                (
                    "lwy_value_release",
                    &["context_ptr", "value_ptr"],
                    "value_status",
                ),
                (
                    "lwy_value_construct",
                    &[
                        "context_ptr",
                        "value_type",
                        "u64",
                        "value_const_ptr",
                        "size",
                    ],
                    "value_result",
                ),
                (
                    "lwy_value_child",
                    &["context_ptr", "value", "value_type", "size"],
                    "value_result",
                ),
                (
                    "lwy_value_inspect",
                    &["context_ptr", "value", "value_type", "u64_ptr", "size_ptr"],
                    "value_status",
                ),
                (
                    "lwy_value_unit",
                    &["context_ptr", "value_type"],
                    "value_result",
                ),
                (
                    "lwy_value_bool",
                    &["context_ptr", "value_type", "bool"],
                    "value_result",
                ),
                (
                    "lwy_value_leaf",
                    &["context_ptr", "value_type", "bytes_const_ptr", "size"],
                    "value_result",
                ),
                (
                    "lwy_value_group_member",
                    &["context_ptr", "group", "size"],
                    "value_result",
                ),
            ],
        ),
        binding(
            CHelperApi::Text,
            "lwy-app/text.h",
            &[
                ("lwy_text_string_leaf_port", &[], "leaf_port"),
                (
                    "lwy_text_validate",
                    &["text_env_ptr", "text_view", "u64_ptr"],
                    "text_status",
                ),
            ],
        ),
        binding(
            CHelperApi::Bytes,
            "lwy-app/bytes.h",
            &[("lwy_bytes_leaf_port", &[], "leaf_port")],
        ),
        binding(
            CHelperApi::Regex,
            "lwy-app/regex.h",
            &[
                (
                    "lwy_regex_value_open",
                    &[
                        "text_env_ptr",
                        "context_ptr",
                        "value",
                        "value_type",
                        "regex_limits",
                        "regex_ptr_ptr",
                    ],
                    "regex_value_status",
                ),
                ("lwy_regex_leaf_port", &[], "leaf_port"),
                (
                    "lwy_regex_value_compile",
                    &[
                        "text_env_ptr",
                        "context_ptr",
                        "value_type",
                        "text_view",
                        "regex_options",
                        "regex_limits",
                    ],
                    "regex_value_result",
                ),
            ],
        ),
        binding(
            CHelperApi::NumericValue,
            "lwy-numeric/value.h",
            &[
                ("lwy_numeric_value_port_v1", &["u32"], "leaf_port"),
                (
                    "lwy_numeric_value_box_v1",
                    &[
                        "context_ptr",
                        "num_arena_ptr",
                        "value_type",
                        "u32",
                        "num_value",
                        "value_ptr",
                    ],
                    "numeric_value_status",
                ),
                (
                    "lwy_numeric_duration_box_v1",
                    &[
                        "context_ptr",
                        "num_arena_ptr",
                        "value_type",
                        "i64",
                        "value_ptr",
                    ],
                    "numeric_value_status",
                ),
                (
                    "lwy_numeric_value_view_v1",
                    &[
                        "context_ptr",
                        "num_arena_ptr",
                        "value",
                        "value_type",
                        "u32",
                        "num_value_ptr",
                    ],
                    "numeric_value_status",
                ),
            ],
        ),
        binding(
            CHelperApi::Collections,
            "lwy-app/collections.h",
            &[
                (
                    "lwy_value_map",
                    &["context_ptr", "value_type", "value_const_ptr", "size"],
                    "value_result",
                ),
                (
                    "lwy_value_set",
                    &["context_ptr", "value_type", "value_const_ptr", "size"],
                    "value_result",
                ),
            ],
        ),
        binding(
            CHelperApi::Codec,
            "lwy-app/codec.h",
            &[
                (
                    "lwy_codec_open",
                    &[
                        "json_env_ptr",
                        "schema_descriptor_const_ptr",
                        "codec_identity",
                        "factory_const_ptr",
                        "size",
                        "codec_ptr_ptr",
                    ],
                    "json_status",
                ),
                (
                    "lwy_codec_close",
                    &["json_env_ptr", "codec_ptr_ptr"],
                    "void",
                ),
                (
                    "lwy_codec_encode",
                    &[
                        "json_env_ptr",
                        "codec_const_ptr",
                        "value",
                        "text_buffer_ptr",
                    ],
                    "json_status",
                ),
                (
                    "lwy_codec_decode",
                    &["json_env_ptr", "codec_const_ptr", "text_view", "value_ptr"],
                    "json_status",
                ),
            ],
        ),
    ]
}
