//! H structural source plan + genuine APP resource/header fixtures. No Source/ABI qualification.
use crate::support::*;
use lwy_codegen::semantic::{
    graph::*, native_declarations::*, render::c::source::*, render::c::*, request::*,
    target_types::*, validate::*,
};
use sha2::{Digest as _, Sha256};
pub const RESOURCE: &[u8] = include_bytes!("fixtures/source-call-contract.json");
macro_rules! headers {($($id:ident=>$name:literal),+)=> {pub static HEADERS:&[CNativeHeaderBytesV1<'static>]=&[$(CNativeHeaderBytesV1{id:HeaderId::$id,bytes:include_bytes!(concat!("fixtures/headers/",$name))}),+];};}
headers! {
    Collections=>"collections.h",Regex=>"regex.h",RuntimeAsync=>"runtime-async.h",CallAsync=>"runtime-call-async.h",CallFrame=>"runtime-call-frame.h",CallNative=>"runtime-call-native.h",CallService=>"runtime-call-service.h",CallTypes=>"runtime-call-types.h",CallWork=>"runtime-call-work.h",Call=>"runtime-call.h",RuntimeHost=>"runtime-host.h",RuntimeResource=>"runtime-resource.h",Runtime=>"runtime.h",Composition=>"source-composition.h",TextWork=>"text-work.h",Text=>"text.h",ValueComposition=>"value-composition.h",Descriptor=>"value-descriptor.h",Linked=>"value-linked.h",ValueWork=>"value-work.h",Value=>"value.h",WorkJoin=>"work-source-join.h",Work=>"work.h"
}
pub struct Continue;
impl lwy_codegen::semantic::render_control::RenderControlProbeV1 for Continue {
    fn poll(&self) -> lwy_codegen::semantic::render_control::RenderControlStateV1 {
        lwy_codegen::semantic::render_control::RenderControlStateV1::Continue
    }
}
pub struct Fixture {
    pub request: TypeEmissionRequest,
    pub declarations: CSourceDeclarations,
    c: CRenderOptions<'static>,
    structural: TargetRenderOptionsV1,
}
pub fn key(category: CSourceKeyCategoryV1, id: u32) -> CSourceSymbolKey {
    CSourceSymbolKey { category, id }
}
impl Fixture {
    pub fn new() -> Self {
        let mut root = callable();
        root.parameters = vec![Parameter {
            ty: TypeId(1),
            ownership: Ownership::Value,
        }];
        let mut request = request(
            vec![
                node(1, TypeShape::Scalar(ScalarKind::Bool)),
                node(2, TypeShape::Scalar(ScalarKind::String)),
                node(3, TypeShape::Callable(root)),
                node(4, TypeShape::Callable(callable())),
            ],
            3,
        );
        request.graph.roots.extend([TypeId(2), TypeId(4)]);
        request.limits.steps = 100_000_000;
        use CSourceKeyCategoryV1 as K;
        let keys = [
            key(K::Shape, 1),
            key(K::Shape, 2),
            key(K::Shape, 3),
            key(K::Shape, 4),
            key(K::Signature, 5),
            key(K::Signature, 6),
            key(K::Code, 7),
            key(K::Code, 8),
            key(K::Code, 9),
            key(K::FrameLayout, 10),
            key(K::ChargeSchedule, 11),
        ]
        .into_iter()
        .map(|key| CSourceKeyEntry {
            key,
            declaration: None,
            type_arguments: vec![],
            origin: OriginId(0),
            owner: revision(),
            native_revision: 1,
            parent: None,
            member: 0,
        })
        .collect();
        let types = (1..=4)
            .map(|id| CSourceTypeDeclaration {
                ty: TypeId(id),
                shape: key(K::Shape, id),
                value_id: u64::from(100 + id),
                revision: 1,
                signature: match id {
                    3 => Some(key(K::Signature, 5)),
                    4 => Some(key(K::Signature, 6)),
                    _ => None,
                },
                widen_to: vec![],
            })
            .collect();
        let declarations = CSourceDeclarations {
            schema: "lwy.c.source-declarations.v1".into(),
            input_identity: digest('d'),
            keys,
            types,
            frames: vec![CFrameDeclaration {
                code: key(K::Code, 7),
                signature: key(K::Signature, 6),
                captures: vec![TypeId(1)],
                locals: vec![key(K::Shape, 1)],
                fields: vec![
                    CControlField {
                        id: 1,
                        kind: CControlFieldKind::U32,
                        length: 1,
                    },
                    CControlField {
                        id: 2,
                        kind: CControlFieldKind::PendingLocator,
                        length: 1,
                    },
                ],
                entry: key(K::Code, 8),
                resume: key(K::Code, 9),
                frame_layout: key(K::FrameLayout, 10),
                charge_schedule: key(K::ChargeSchedule, 11),
            }],
            origins: request.origins.clone(),
        };
        let structural = TargetRenderOptionsV1 {
            package: TargetPackagePlanV1 {
                profile: ProfileId {
                    id: "H.c17".into(),
                    revision: revision(),
                },
                package: NativePackageRef {
                    ecosystem: PackageEcosystemV1::Cmake,
                    identity: "H".into(),
                    version: "1.0.0".into(),
                    content: digest('a'),
                    public_entry: "H".into(),
                },
                module_roots: vec![],
                dependencies: vec![],
                symbol_limit: 31,
            },
            bindings: vec![],
            opaque: vec![],
            layouts: vec![],
        };
        Self {
            request,
            declarations,
            c: CRenderOptions {
                abi: abi(),
                helpers: vec![],
                factories: vec![],
                cancelled: &|| false,
            },
            structural,
        }
    }
    pub fn validation(&self) -> RenderValidationContext {
        RenderValidationContext {
            semantics: self.request.graph.semantics.clone(),
            opaque_declarations: vec![],
        }
    }
    pub fn candidate<'a>(&self, actual: &'a CNativePackageBindingV1) -> CNativeCandidateV1<'a> {
        CNativeCandidateV1 {
            resource_bytes: RESOURCE,
            headers: HEADERS,
            actual,
        }
    }
    pub fn options<'s, 'd, 'a>(
        &'s self,
        native: &'s CSourceNativeSelectionV1<'d, 'a>,
        requirements: &'s CNativeSelectionRequirementsV1,
    ) -> CSourceRenderOptions<'s, 'd, 'a> {
        CSourceRenderOptions {
            c: &self.c,
            structural: &self.structural,
            helpers: CSourceHelperSelection {
                native,
                requirements,
            },
        }
    }
    pub fn expected(&self) -> CNativeExpectedV1 {
        // Original immutable fixture approval is established before all mutations. Opaque
        // archive/profile locks below are explicitly H, not claims about a real native build.
        let mut artifacts = vec![CNativeArtifactLockV1 {
            role: CNativeArtifactRoleV1::Resource,
            content: Digest(
                "901e7832288c94f11618219e10937233225cc5cbaeb66a17c59ae747afb853c0".into(),
            ),
            bytes: 27892,
        }];
        artifacts.extend(HEADERS.iter().map(|h| CNativeArtifactLockV1 {
            role: CNativeArtifactRoleV1::Header(h.id),
            content: Digest(format!("{:x}", Sha256::digest(h.bytes))),
            bytes: h.bytes.len() as u64,
        }));
        artifacts.extend(
            [
                CNativeArtifactRoleV1::CoreArchive,
                CNativeArtifactRoleV1::PackageConfig,
                CNativeArtifactRoleV1::PackageTargets,
                CNativeArtifactRoleV1::PackageVersionConfig,
            ]
            .map(|role| CNativeArtifactLockV1 {
                role,
                content: digest('a'),
                bytes: 1,
            }),
        );
        CNativeExpectedV1 {
            original: CNativePackageBindingV1 {
                package_version: "0.1.1".into(),
                catalogue_revision: 1,
                surface: CNativeSurfaceV1::C01V1,
                artifacts,
                build: CNativeBuildLockV1 {
                    app_source: digest('a'),
                    package_payload: digest('b'),
                    toolchain: digest('c'),
                    sdk_crt: digest('d'),
                    abi_flags: digest('e'),
                    profile: digest('f'),
                    lane: CNativeLaneV1::Normal,
                    abi: abi(),
                },
            },
            requirements: CNativeSelectionRequirementsV1 {
                input_identity: digest('d'),
                key_inventory: digest('b'),
                source_selectors: vec![
                    CSourceHelperApi::SourceCallV4,
                    CSourceHelperApi::SourceCompositionV1,
                    CSourceHelperApi::ValueCompositionV1,
                ],
                support: CSourceSupportApiV1::ALL.to_vec(),
                semantic_helpers: vec![],
                uses: vec![
                    CNativeUseV1 {
                        function: FunctionId::lwy_call_values,
                        site: CNativeUseSiteV1::ImageBind,
                    },
                    CNativeUseV1 {
                        function: FunctionId::lwy_text_string_leaf_work_port_v1,
                        site: CNativeUseSiteV1::ImageBind,
                    },
                ],
                data_types: {
                    let mut types = NativeTypeId::ALL.to_vec();
                    types.sort_by_key(|id| id.spelling());
                    types
                },
                callbacks: vec![CallbackId::Resume],
            },
        }
    }
}

impl Fixture {
    /// Same graph for baseline and widening cases: only the explicitly selected
    /// widening edges change, so each edge must additionally inspect all parameters.
    pub fn long_callable(parameters: usize, views: u32) -> Self {
        let mut fixture = Self::new();
        for node in &mut fixture.request.graph.nodes {
            if let TypeShape::Callable(call) = &mut node.shape {
                call.parameters = vec![
                    Parameter {
                        ty: TypeId(1),
                        ownership: Ownership::Value
                    };
                    parameters
                ];
            }
        }
        let shape = fixture.request.graph.nodes[3].shape.clone();
        for offset in 0..views {
            let id = 5 + offset;
            fixture.request.graph.nodes.push(node(id, shape.clone()));
            fixture.request.graph.roots.push(TypeId(id));
            let shape_key = key(CSourceKeyCategoryV1::Shape, 12 + offset * 2);
            let signature_key = key(CSourceKeyCategoryV1::Signature, 13 + offset * 2);
            for key in [shape_key, signature_key] {
                fixture.declarations.keys.push(CSourceKeyEntry {
                    key,
                    declaration: None,
                    type_arguments: vec![],
                    origin: OriginId(0),
                    owner: revision(),
                    native_revision: 1,
                    parent: None,
                    member: 0,
                });
            }
            fixture.declarations.types.push(CSourceTypeDeclaration {
                ty: TypeId(id),
                shape: shape_key,
                value_id: u64::from(100 + id),
                revision: 1,
                signature: Some(signature_key),
                widen_to: vec![],
            });
        }
        fixture.declarations.keys.sort_by_key(|row| row.key);
        fixture
    }
}
mod render_regressions;
