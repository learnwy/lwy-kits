use super::preparation_test_support::*;
use super::super::*;
use crate::semantic::{graph::*, render_control::*, request::*, target_types::*, validate::*};
use std::cell::Cell;
struct Probe(Cell<RenderControlStateV1>, Cell<u64>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.1.set(self.1.get() + 1);
        self.0.get()
    }
}
fn structural(binding: &TargetRequestBindingV1) -> TargetRenderOptionsV1 {
    TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "fixture".into(),
                revision: binding.profile.clone(),
            },
            package: NativePackageRef {
                ecosystem: PackageEcosystemV1::Npm,
                identity: "fixture".into(),
                version: "1.0.0".into(),
                content: digest(b"package"),
                public_entry: "fixture".into(),
            },
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 256,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    }
}
fn inputs() -> TargetResourceInputsV1 {
    let symbol = symbol("List", DeclarationKind::Alias);
    TargetResourceInputsV1 {
        declarations: vec![DeclarationBindingV1 {
            symbol: symbol.clone(),
            origin: OriginId(1),
            body: DeclarationBodyV1::Type {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
            },
        }],
        support_types: vec![SupportTypeDefinitionV1 {
            reference: TargetTypeRefV1::Library {
                declaration: symbol,
                arguments: vec![],
            },
            origin: OriginId(1),
            derives: vec![],
            shape: ProjectedTypeShapeV1::List(TargetTypeRefV1::Graph(TypeId(17))),
        }],
    }
}
#[test]
fn pre_view_resolves_real_graph_and_supplied_library_before_any_api_exists() {
    let request = request();
    let binding = binding();
    let structural = structural(&binding);
    let inputs = inputs();
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view =
        prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner).unwrap();
    let mut moved = owner;
    assert!(matches!(
        view.definition_with_work(&TargetTypeRefV1::Graph(TypeId(17)), &mut moved)
            .unwrap()
            .body,
        DefinitionBodyV1::RequestNode {
            type_id: TypeId(17)
        }
    ));
    let library = view
        .definition_with_work(&inputs.support_types[0].reference, &mut moved)
        .unwrap();
    assert!(matches!(
        library.body,
        DefinitionBodyV1::LibraryInstance {
            shape: ProjectedTypeShapeV1::List(DefinitionIdV1(0)),
            ..
        }
    ));
    assert_eq!(
        view.definition_by_id_with_work(library.id, &mut moved)
            .unwrap(),
        library
    );
    assert_eq!(
        view.declaration_with_work(&inputs.declarations[0].symbol, &mut moved)
            .unwrap(),
        &inputs.declarations[0]
    );
    let mut fresh = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        view.definition_by_id_with_work(DefinitionIdV1(0), &mut fresh),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        view.definition_by_id_with_work(DefinitionIdV1(0), &mut fresh),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    let polls = probe.1.get();
    drop(view);
    assert_eq!(polls, probe.1.get());
}
#[test]
fn every_supplied_support_is_checked_even_without_final_api_reachability() {
    for case in 0..10 {
        let mut request = request();
        let binding = binding();
        let mut structural = structural(&binding);
        let mut inputs = inputs();
        match case {
            0 => inputs.support_types[0].origin = OriginId(999),
            1 => {
                inputs.support_types[0].shape =
                    ProjectedTypeShapeV1::List(TargetTypeRefV1::Graph(TypeId(999)))
            }
            2 => inputs.support_types.push(inputs.support_types[0].clone()),
            3 => inputs.declarations.clear(),
            4 => {
                inputs.support_types[0].reference = TargetTypeRefV1::Library {
                    declaration: inputs.declarations[0].symbol.clone(),
                    arguments: vec![TargetTypeRefV1::Graph(TypeId(17))],
                }
            }
            5 => inputs.declarations[0].origin = OriginId(999),
            6 => request.limits.type_nodes = 1,
            7..=9 => {
                structural.layouts.push(FrameLayoutV1 {
                    symbol: inputs.declarations[0].symbol.clone(),
                    origin: if case == 7 {
                        OriginId(999)
                    } else {
                        OriginId(1)
                    },
                    slots: vec![FrameSlotV1 {
                        name: "value".into(),
                        origin: OriginId(1),
                        kind: if case == 8 {
                            FrameSlotKindV1::Value(TypeId(999))
                        } else {
                            FrameSlotKindV1::OwnedGuard(TypeId(17))
                        },
                    }],
                });
            }
            _ => unreachable!(),
        }
        let options = TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &binding,
            resource_inputs: &inputs,
        };
        let validation = RenderValidationContext {
            semantics: request.graph.semantics.clone(),
            opaque_declarations: vec![],
        };
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        assert!(
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .is_err(),
            "case {case}"
        );
    }
}

#[test]
fn cumulative_preparation_limits_and_every_poll_preserve_first_terminal() {
    let request = request();
    let binding = binding();
    let structural = structural(&binding);
    let inputs = inputs();
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    for interval in [1, 256] {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let view =
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .unwrap();
        let used = owner.performed();
        let mut fresh = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        fresh.tighten_steps(used).unwrap();
        assert!(
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut fresh)
                .is_ok()
        );
        owner.tighten_steps(used).unwrap();
        assert!(
            view.definition_by_id_with_work(DefinitionIdV1(0), &mut owner)
                .is_err()
        );
        assert!(
            prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                .is_err()
        );
    }
    struct StopAt {
        polls: Cell<u64>,
        at: u64,
        stop: RenderControlStateV1,
    }
    impl RenderControlProbeV1 for StopAt {
        fn poll(&self) -> RenderControlStateV1 {
            let now = self.polls.get() + 1;
            self.polls.set(now);
            if now >= self.at {
                self.stop
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    drop(
        prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner).unwrap(),
    );
    let last = probe.1.get();
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        for at in [2, last / 2, last] {
            let probe = StopAt {
                polls: Cell::new(0),
                at,
                stop,
            };
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            let error =
                prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
                    .err()
                    .unwrap();
            assert!(matches!(
                (stop, error),
                (
                    RenderControlStateV1::Cancelled,
                    SourceTypeRenderErrorV1::Cancelled
                ) | (
                    RenderControlStateV1::Invalidated,
                    SourceTypeRenderErrorV1::Invalidated
                )
            ));
            let count = probe.polls.get();
            assert!(owner.poll().is_err());
            assert_eq!(count, probe.polls.get());
        }
    }
}

mod disposal;

mod scan;
mod native_export;

#[test]
fn numeric_original_ids_across_decimal_widths_keep_dense_numeric_order() {
    let mut request = request();
    request.graph.nodes = [100, 9, 10]
        .into_iter()
        .map(|id| TypeNode {
            id: TypeId(id),
            origin: OriginId(1),
            shape: TypeShape::Scalar(ScalarKind::Bool),
            derives: vec![],
        })
        .collect();
    request.graph.roots = vec![TypeId(9)];
    let binding = binding();
    let structural = structural(&binding);
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let options = TargetTypeAssemblyOptionsV1 {
        internal_hasher: None,
        structural: &structural,
        binding: &binding,
        resource_inputs: &inputs,
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepare_target_type_view_with_work_v1(&request, &options, &validation, &mut owner)
        .expect("valid original IDs must not depend on their decimal spelling widths");
    for (index, id) in [9, 10, 100].into_iter().enumerate() {
        let by_ref = view
            .definition_with_work(&TargetTypeRefV1::Graph(TypeId(id)), &mut owner)
            .unwrap();
        assert_eq!(by_ref.id, DefinitionIdV1(index as u32));
        assert!(
            matches!(by_ref.body, DefinitionBodyV1::RequestNode { type_id } if type_id == TypeId(id))
        );
    }
}

mod composition;
