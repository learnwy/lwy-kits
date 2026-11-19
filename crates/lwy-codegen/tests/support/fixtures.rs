use lwy_codegen::semantic::{codec_plan::*, graph::*, request::*};
pub fn digest(n: char) -> Digest {
    Digest(n.to_string().repeat(64))
}
pub fn revision() -> Revision {
    Revision {
        component: "synthetic.semantics".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: digest('a'),
    }
}
pub fn module() -> ModuleId {
    ModuleId {
        package: PackageInstanceId {
            name: "synthetic".into(),
            version: SemVersion {
                major: 1,
                minor: 0,
                patch: 0,
                prerelease: None,
                build: None,
            },
            source: digest('b'),
        },
        path: vec!["model".into()],
    }
}
pub fn symbol(name: &str, kind: DeclarationKind) -> RenderSymbolId {
    RenderSymbolId {
        module: module(),
        declaration_path: vec![name.into()],
        kind,
        occurrence: None,
    }
}
pub fn identity(name: &str, kind: DeclarationKind) -> ConcreteTypeIdentity {
    ConcreteTypeIdentity {
        declaration: symbol(name, kind),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    }
}
pub fn node(id: u32, shape: TypeShape) -> TypeNode {
    TypeNode {
        id: TypeId(id),
        shape,
        origin: OriginId(0),
        derives: vec![],
    }
}
pub fn field(name: &str, ty: u32, optional: bool) -> RenderedField {
    RenderedField {
        name: name.into(),
        wire_name: name.into(),
        ty: TypeId(ty),
        optional,
        visibility: Visibility::Public,
        origin: OriginId(0),
    }
}
pub fn request(nodes: Vec<TypeNode>, root: u32) -> TypeEmissionRequest {
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision(),
            nodes,
            roots: vec![TypeId(root)],
            aliases: vec![],
        },
        dialect: Dialect::C,
        module_names: vec![ModuleName {
            module: module(),
            target: vec!["model".into()],
        }],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: digest('c'),
            entries: vec![OriginEntry {
                id: OriginId(0),
                source: None,
                parents: vec![],
                transform: OriginTransform::Synthetic,
                symbol: None,
                instance: None,
                helper: None,
            }],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 10_000,
            artifact_files: 20,
            artifact_bytes: 1_000_000,
            steps: 1_000_000,
        },
    }
}
pub fn codec(root: u32) -> CodecRequest {
    CodecRequest {
        root: TypeId(root),
        identity: CodecIdentity {
            edition: "L1".into(),
            package: "synthetic".into(),
            module: "model".into(),
            root_type: format!("Root{root}"),
            profile: CodecProfile::PortableJsonV1,
            schema_version: 1,
        },
        newtype_conversions: vec![],
    }
}
pub fn tree() -> TypeEmissionRequest {
    let mut id = identity("Tree", DeclarationKind::Union);
    id.type_arguments = vec![TypeId(1)];
    id.argument_order = vec![NominalArgumentV1::Type];
    let mut r = request(
        vec![
            node(1, TypeShape::Scalar(ScalarKind::Decimal)),
            node(
                2,
                TypeShape::Union {
                    identity: id,
                    tag: "kind".into(),
                    cases: vec![
                        UnionCase {
                            name: "leaf".into(),
                            tag: "leaf".into(),
                            fields: vec![field("value", 1, false)],
                            constructor_visibility: Visibility::Public,
                        },
                        UnionCase {
                            name: "branch".into(),
                            tag: "branch".into(),
                            fields: vec![field("children", 3, false)],
                            constructor_visibility: Visibility::Public,
                        },
                    ],
                },
            ),
            node(3, TypeShape::List(TypeId(2))),
        ],
        2,
    );
    r.graph.aliases.push(TypeAlias {
        symbol: symbol("TreeAlias", DeclarationKind::Alias),
        target: TypeId(2),
        visibility: Visibility::Public,
        origin: OriginId(0),
    });
    r.codecs.push(codec(2));
    r
}
pub fn callable() -> Callable {
    Callable {
        mode: CallMode::Sync,
        parameters: vec![],
        returns: TypeId(1),
        return_ownership: ReturnOwnership::Value,
        effects: vec![],
    }
}
pub fn abi() -> RenderAbiContract {
    RenderAbiContract {
        id: "synthetic.abi".into(),
        major: 1,
        minor: 0,
        calling_convention: CallingConvention::C,
        target_triple: "x86_64-unknown-linux-gnu".into(),
        pointer_bits: 64,
        byte_bits: 8,
        endianness: Endianness::Little,
        layout: AbiLayout::OpaqueV1,
        allocator_id: None,
        panic_exception_mode: PanicExceptionMode::NoForeignUnwind,
        thread_contract: revision(),
    }
}
pub fn signature() -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![],
        returns: DeclType::Tuple(vec![]),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
pub fn helper(name: &str) -> HelperContract {
    HelperContract {
        id: name.into(),
        revision: revision(),
        public_entry: "synthetic/helper".into(),
        symbols: vec![HelperSymbol {
            id: "create".into(),
            signature: signature(),
            abi: Some(abi()),
        }],
        algorithm_revision: revision(),
        data_revisions: vec![],
        catalogue_leaves: vec!["T/04".into()],
        transitive: vec![],
    }
}
pub fn requirement(name: &str) -> HelperRequirement {
    HelperRequirement {
        contract_id: name.into(),
        revision: revision(),
        symbols: vec!["create".into()],
    }
}
