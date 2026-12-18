//! Synthetic typed framed helper facts; no native or source execution claim.
use crate::fixture::*;
use crate::plan_fixture::PlanFixture;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, symbol::*, target_binding_plan::*, target_resource::*,
    target_types::*,
};
#[path = "frame_inputs.rs"]
mod inputs;
pub struct FrameFixture {
    pub base: PlanFixture,
    pub runtime: bool,
    pub native: bool,
    pub stored: bool,
    pub spans: Vec<(EmittedSymbol, u64, u64)>,
    pub native_ref: Option<ArtifactRefV1>,
    pub native_members: Vec<String>,
}
fn emit(f: &mut PlanFixture, name: &str, kind: &str) -> (EmittedSymbol, u64, u64) {
    let file = &mut f.types.rendered.files[0];
    let start = file.bytes.len() as u64;
    file.bytes.extend_from_slice(
        format!("{kind} {name} {{ synthetic fixture declaration }}\n").as_bytes(),
    );
    let end = file.bytes.len() as u64;
    file.content = digest(&file.bytes);
    (
        EmittedSymbol {
            module: vec!["operations".into()],
            name: name.into(),
            artifact: file.path.clone(),
        },
        start,
        end,
    )
}
impl FrameFixture {
    pub fn new(runtime: bool, native: bool, stored: bool) -> Self {
        let mut f = PlanFixture::new(false);
        let callback = f.plan.instances[0].normalized_signature.clone();
        let callable = DeclType::Callable(Box::new(callback.clone()));
        if stored {
            let parameter = DeclType::Tuple(vec![callable.clone()]);
            let instance = &mut f.plan.instances[0];
            instance.normalized_signature.parameters[0].ty = parameter.clone();
            instance.key.signature.parameters[0].ty = parameter;
            instance.signature_basis =
                SignatureBasisV1::DeclarationSignature(instance.normalized_signature.clone());
            instance.selection.declaration = instance.normalized_signature.clone();
            let LeafDispositionKindV1::CallableTemplate { signature, .. } =
                &mut f.plan.index[0].disposition
            else {
                unreachable!()
            };
            *signature = instance.normalized_signature.clone();
            f.request.helper_contracts[0].symbols[0].signature =
                instance.normalized_signature.clone();
        }
        let probe = Probe(
            std::cell::Cell::new(RenderControlStateV1::Continue),
            std::cell::Cell::new(0),
        );
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let convention = if runtime {
            TargetConventionV1::RuntimeIntrinsic
        } else {
            TargetConventionV1::CallbackFrame
        };
        let names = {
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            allocate_target_binding_symbols_with_work_v1(
                &f.request,
                &f.plan.instances[0].leaf,
                &f.plan.instances[0].key,
                convention,
                &BindingSymbolLocationV1 {
                    package: &f.package.package,
                    module: &["operations".into()],
                    kind: TargetSymbolKindV1::Function,
                    token_limit: 100_000,
                    qualified_limit: 200_000,
                },
                &f.package,
                &[],
                &[],
                &mut work,
            )
            .unwrap()
        };
        let parameter_ref = TargetTypeRefV1::Graph(TypeId(if stored { 19 } else { 17 }));
        let result = TargetTypeRefV1::Graph(TypeId(17));
        let mut roles = Vec::new();
        for (role, target) in names.roles {
            let parameters = match role {
                BindingRoleKindV1::Begin => {
                    let mut values = vec![BindingParameterV1::Source {
                        r#type: parameter_ref.clone(),
                        ownership: Ownership::Value,
                    }];
                    if runtime {
                        values.push(BindingParameterV1::Activation {
                            frame: f.source_symbol.clone(),
                            result: result.clone(),
                            return_ownership: ReturnOwnership::Value,
                        });
                    }
                    values
                }
                BindingRoleKindV1::Resume => vec![
                    BindingParameterV1::HelperFrame,
                    if runtime {
                        BindingParameterV1::ResumeEvent
                    } else {
                        BindingParameterV1::CallbackReturn
                    },
                ],
                BindingRoleKindV1::Cancel => vec![BindingParameterV1::HelperFrame],
                BindingRoleKindV1::Ack => vec![
                    BindingParameterV1::HelperFrame,
                    BindingParameterV1::CancellationAck,
                ],
                _ => unreachable!(),
            };
            let returns = if matches!(role, BindingRoleKindV1::Cancel | BindingRoleKindV1::Ack) {
                BindingReturnV1::CleanupStep
            } else if runtime {
                BindingReturnV1::FrameAction
            } else {
                BindingReturnV1::HelperStep {
                    result: result.clone(),
                    ownership: ReturnOwnership::Value,
                }
            };
            roles.push(BindingRoleV1 {
                role,
                target,
                abi: f.plan.instances[0].selection.abi.clone(),
                signature: BindingEntrySignatureV1 {
                    context: BindingEntryContextV1::Call,
                    parameters,
                    returns,
                },
            });
        }
        f.plan.instances[0].selection.target = names.primary;
        f.plan.instances[0].selection.convention = convention;
        f.plan.instances[0].convention = convention;
        f.plan.instances[0].roles = roles;
        f.rebuild();
        let prefix =
            b"type Value = boolean;\nfunction makeValue(): Value { return false; }\n".len() as u64;
        let mut spans = vec![(
            EmittedSymbol {
                module: vec!["operations".into()],
                name: f.plan.instances[0].roles[0].target.name.clone(),
                artifact: f.types.rendered.files[0].path.clone(),
            },
            prefix,
            f.types.rendered.files[0].bytes.len() as u64,
        )];
        for i in 1..f.plan.instances[0].roles.len() {
            let name = f.plan.instances[0].roles[i].target.name.clone();
            spans.push(emit(&mut f, &name, "function"));
        }
        let frame = emit(&mut f, "Frame", "type");
        let create = emit(&mut f, "frameCreate", "function");
        let drop_values = emit(&mut f, "frameDrop", "function");
        let transfer = emit(&mut f, "frameTransfer", "function");
        for (symbol, start, end) in [&frame, &create, &drop_values, &transfer] {
            f.projection.symbol_bindings.push(SymbolBindingV1 {
                target: symbol.clone(),
                declaration_start: *start,
                declaration_end: *end,
                origin: OriginId(1),
                helpers: vec![],
            });
        }
        f.types.api.frames = vec![FrameSymbolsV1 {
            symbol: f.source_symbol.clone(),
            type_symbol: frame.0.clone(),
            create: create.0,
            drop_values: drop_values.0,
            transfer_guard: transfer.0,
            slots: vec![],
        }];
        f.projection.layouts = vec![FrameLayoutV1 {
            symbol: f.source_symbol.clone(),
            origin: OriginId(1),
            slots: vec![],
        }];
        // Existing symbol table indexes are assigned only after canonical final order.
        f.projection.symbol_bindings.sort_by(|a, b| {
            (&a.target.artifact, &a.target.module, &a.target.name).cmp(&(
                &b.target.artifact,
                &b.target.module,
                &b.target.name,
            ))
        });
        let old = &f.types.api.operations[0].target;
        f.projection.operation_links[0].symbol = f
            .projection
            .symbol_bindings
            .iter()
            .position(|s| s.target == *old)
            .unwrap() as u32;
        let mut channels = Vec::new();
        if !stored {
            channels.push(BindingChannelV1 {
                index: 0,
                origin: OriginId(1),
                payload: BindingChannelPayloadV1::SourceCallback {
                    signature: callback.clone(),
                    parameters: vec![TargetParameterV1 {
                        r#type: result.clone(),
                        ownership: Ownership::Value,
                    }],
                    result: result.clone(),
                    return_ownership: ReturnOwnership::Value,
                    callable_type: TargetTypeRefV1::Graph(TypeId(18)),
                },
            });
        }
        let mut native_ref = None;
        let native_members = vec!["complete".into(), "dispose".into()];
        if native {
            let bytes=b"{\"complete\":\"typed original receipt\",\"dispose\":\"owned terminal acknowledgement\"}".to_vec();
            let revision = Revision {
                component: "synthetic-native-protocol".into(),
                major: 1,
                minor: 0,
                patch: 0,
                content: digest(&bytes),
            };
            channels.push(BindingChannelV1 {
                index: channels.len() as u32,
                origin: OriginId(1),
                payload: BindingChannelPayloadV1::NativeEvent {
                    contract: revision.clone(),
                    protocol_symbol: "Recovery".into(),
                    completion_member: "complete".into(),
                    disposal_member: "dispose".into(),
                },
            });
            let artifact = ArtifactFile {
                path: "native-protocol.json".into(),
                kind: ArtifactKind::Resource,
                media_type: "application/json".into(),
                bytes,
                content: revision.content.clone(),
                origin_ids: vec![OriginId(1)],
            };
            native_ref = Some(crate::plan_fixture::reference(&artifact));
            f.types.rendered.files.push(artifact);
            f.projection.binding.inputs.push(TargetInputRevisionV1 {
                kind: TargetInputKindV1::Abi,
                key: "native-protocol".into(),
                revision,
            });
            f.plan.binding = f.projection.binding.clone();
        }
        use ControlTypeRoleV1::*;
        let required = if runtime && !stored {
            vec![
                HelperFrame,
                CallbackRequest,
                CallbackReturn,
                ResumeEvent,
                CancellationAck,
                Activation,
                CompletionSlot,
            ]
        } else if runtime {
            vec![
                HelperFrame,
                ResumeEvent,
                CancellationAck,
                Activation,
                CompletionSlot,
            ]
        } else {
            vec![
                HelperFrame,
                CallbackRequest,
                CallbackReturn,
                CancellationAck,
            ]
        };
        let mut control_types = Vec::new();
        for role in required {
            let name = match role {
                HelperFrame => "Frame",
                CallbackRequest => "CallbackRequest",
                CallbackReturn => "CallbackReturn",
                ResumeEvent => "ResumeEvent",
                CancellationAck => "CancellationAck",
                Activation => "Activation",
                CompletionSlot => "CompletionSlot",
            };
            if role == HelperFrame {
                spans.push(frame.clone());
            } else {
                spans.push(emit(&mut f, name, "type"));
            }
            control_types.push(ControlTypeSymbolV1 {
                role,
                target: ControlTypeTargetV1 {
                    package: f.package.package.clone(),
                    module: vec!["operations".into()],
                    name: name.into(),
                },
            });
        }
        f.plan.instances[0].control = Some(BindingControlPlanV1 {
            frame: f.source_symbol.clone(),
            channels,
            types: control_types,
        });
        f.request.graph.nodes.push(TypeNode {
            id: TypeId(18),
            origin: OriginId(1),
            shape: TypeShape::Callable(Callable {
                mode: CallMode::Sync,
                parameters: vec![Parameter {
                    ty: TypeId(17),
                    ownership: Ownership::Value,
                }],
                returns: TypeId(17),
                return_ownership: ReturnOwnership::Value,
                effects: vec![],
            }),
            derives: vec![],
        });
        if stored {
            f.request.graph.nodes.push(TypeNode {
                id: TypeId(19),
                origin: OriginId(1),
                shape: TypeShape::Tuple(vec![TypeId(18)]),
                derives: vec![],
            });
        }
        let closure = target_definition_closure_v1(
            &f.request,
            &f.types.api,
            &TargetResourceInputsV1 {
                declarations: f.projection.declarations.clone(),
                support_types: vec![],
            },
            &control,
        )
        .unwrap();
        f.projection.definitions = closure.definitions;
        f.projection.type_map = closure.type_map;
        Self {
            base: f,
            runtime,
            native,
            stored,
            spans,
            native_ref,
            native_members,
        }
    }
}
