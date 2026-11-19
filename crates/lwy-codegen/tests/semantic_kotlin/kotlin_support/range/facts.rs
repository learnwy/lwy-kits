//! Decode only the retained Task 78 checked std declaration slice used by this fixture.
use lwy_codegen::semantic::{
    graph::*,
    request::*,
    target_binding_plan::{BindingBuiltinCategoryV1, BindingBuiltinInputV1, BuiltinSourceRef},
};
use serde_json::Value;

pub(super) struct Facts {
    pub range: RenderSymbolId,
    pub limits: RenderSymbolId,
    pub size_error: RenderSymbolId,
    pub semantics: Revision,
    pub integers: Vec<(String, RenderSymbolId)>,
    debug: BuiltinSourceRef,
    signature: DeclSignature,
    requirements: Vec<HelperRequirement>,
}

impl Facts {
    pub fn builtin(&self) -> BindingBuiltinInputV1<'_> {
        BindingBuiltinInputV1 {
            leaf: "FMT/debug",
            source: &self.debug,
            category: BindingBuiltinCategoryV1::Intrinsic,
            static_only: false,
            signature: Some(&self.signature),
            semantics: &self.semantics,
            requirements: &self.requirements,
        }
    }
}

fn str_at(value: &Value) -> &str {
    value.as_str().expect("captured string")
}

fn number(value: &Value) -> u32 {
    str_at(value).parse().expect("captured u32")
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("captured sequence")
        .iter()
        .map(|v| str_at(v).to_owned())
        .collect()
}

fn revision(value: &Value) -> Revision {
    Revision {
        component: str_at(&value["component"]).into(),
        major: number(&value["major"]),
        minor: number(&value["minor"]),
        patch: number(&value["patch"]),
        content: Digest(str_at(&value["content"]).into()),
    }
}

fn symbol(value: &Value) -> RenderSymbolId {
    let package = &value["module"]["package"];
    let version = &package["version"];
    assert!(value["occurrence"].is_null());
    assert!(version["prerelease"].is_null() && version["build"].is_null());
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: str_at(&package["name"]).into(),
                version: SemVersion {
                    major: number(&version["major"]),
                    minor: number(&version["minor"]),
                    patch: number(&version["patch"]),
                    prerelease: None,
                    build: None,
                },
                source: Digest(str_at(&package["source"]).into()),
            },
            path: strings(&value["module"]["path"]),
        },
        declaration_path: strings(&value["declaration_path"]),
        kind: match str_at(&value["kind"]["tag"]) {
            "BuiltinType" => DeclarationKind::BuiltinType,
            "Function" => DeclarationKind::Function,
            "Enum" => DeclarationKind::Enum,
            "Record" => DeclarationKind::Record,
            "Union" => DeclarationKind::Union,
            "Trait" => DeclarationKind::Trait,
            _ => panic!("unexpected captured declaration kind"),
        },
        occurrence: None,
    }
}

fn ty(value: &Value) -> DeclType {
    let fields = &value["fields"];
    match str_at(&value["tag"]) {
        "Parameter" => DeclType::Parameter(number(&fields[0])),
        "Named" => DeclType::Named {
            symbol: symbol(&fields[0]),
            args: fields[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|argument| {
                    assert_eq!(argument["tag"], "Type");
                    DeclArgument::Type(ty(&argument["fields"][0]))
                })
                .collect(),
        },
        _ => panic!("unexpected captured Debug type"),
    }
}

pub(super) fn read() -> Facts {
    let data: Value = serde_json::from_str(include_str!("std-debug-capture.json")).unwrap();
    let debug = &data["debug"];
    let signature = &debug["signature"];
    let result_args = &signature["returns"]["fields"][1];
    let bounds = &signature["type_parameters"][0]["bounds"][0];
    assert_eq!(debug["leaf"], "FMT/debug");
    assert_eq!(debug["source"]["tag"], "Symbol");
    assert_eq!(debug["category"]["tag"], "Intrinsic");
    assert_eq!(debug["static_only"], false);
    assert_eq!(signature["call_mode"]["tag"], "Sync");
    assert_eq!(signature["return_ownership"]["tag"], "Value");
    for empty in [
        &signature["effects"],
        &signature["const_parameters"],
        &signature["codec_profile_parameters"],
        &bounds["arguments"],
    ] {
        assert!(empty.as_array().unwrap().is_empty());
    }
    Facts {
        range: symbol(&data["range"]),
        limits: symbol(&signature["parameters"][1]["ty"]["fields"][0]),
        size_error: symbol(&result_args[1]["fields"][0]["fields"][0]),
        semantics: revision(&debug["semantics"]),
        integers: data["integers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|integer| {
                (
                    str_at(&integer["kind"]["tag"]).into(),
                    symbol(&integer["declaration"]),
                )
            })
            .collect(),
        debug: BuiltinSourceRef::Symbol(symbol(&debug["source"]["fields"][0])),
        signature: DeclSignature {
            type_parameters: vec![TypeParameterDecl {
                name: str_at(&signature["type_parameters"][0]["name"]).into(),
                bounds: vec![BoundDecl {
                    trait_symbol: symbol(&bounds["trait_symbol"]),
                    arguments: vec![],
                }],
            }],
            const_parameters: vec![],
            codec_profile_parameters: vec![],
            parameters: signature["parameters"]
                .as_array()
                .unwrap()
                .iter()
                .map(|parameter| {
                    assert_eq!(parameter["ownership"]["tag"], "Value");
                    ParameterDecl {
                        name: str_at(&parameter["name"]).into(),
                        ty: ty(&parameter["ty"]),
                        ownership: Ownership::Value,
                    }
                })
                .collect(),
            returns: ty(&signature["returns"]),
            return_ownership: ReturnOwnership::Value,
            call_mode: DeclCallMode::Sync,
            effects: vec![],
        },
        requirements: debug["requirements"]
            .as_array()
            .unwrap()
            .iter()
            .map(|requirement| HelperRequirement {
                contract_id: str_at(&requirement["contract_id"]).into(),
                revision: revision(&requirement["revision"]),
                symbols: strings(&requirement["symbols"]),
            })
            .collect(),
    }
}
