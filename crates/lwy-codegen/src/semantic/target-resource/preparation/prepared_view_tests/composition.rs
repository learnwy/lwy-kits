//! Checked prepared metadata composes with the original semantic meter.
use super::*;
use crate::semantic::{
    target_binding_plan::TargetBindingReadErrorV1, target_resource::wire::closed_wire::Kernel,
};
use TargetResourceReadErrorV1 as E;

fn prepared(
    request: &TypeEmissionRequest,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> PreparedTargetTypeViewV1 {
    let binding = binding();
    let mut structural = structural(&binding);
    let inputs = inputs();
    structural.layouts.push(FrameLayoutV1 {
        symbol: inputs.declarations[0].symbol.clone(),
        origin: OriginId(1),
        slots: vec![FrameSlotV1 {
            name: "value".into(),
            origin: OriginId(1),
            kind: FrameSlotKindV1::Value(TypeId(17)),
        }],
    });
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
    prepare_target_type_view_with_work_v1(request, &options, &validation, owner).unwrap()
}

fn inspect<'s>(
    request: &'s TypeEmissionRequest,
    closure: &'s TargetDefinitionClosureV1,
    layouts: &'s [FrameLayoutV1],
    k: &mut Kernel<'_, '_>,
) -> Result<&'s TypeNode, E> {
    let node = k
        .find(&request.graph.nodes, &TypeId(17), |node| &node.id)?
        .ok_or(E::MissingReference)?;
    let declaration = k
        .find(
            &closure.declarations,
            &symbol("List", DeclarationKind::Alias),
            |declaration| &declaration.symbol,
        )?
        .ok_or(E::MissingReference)?;
    let mapped = k
        .find(&closure.type_map, &node.id, |entry| &entry.type_id)?
        .ok_or(E::MissingReference)?;
    let definition = k
        .find(&closure.definitions, &mapped.definition, |entry| &entry.id)?
        .ok_or(E::MissingReference)?;
    assert!(
        matches!(definition.body, DefinitionBodyV1::RequestNode { type_id } if type_id == node.id)
    );
    let layout = k
        .find(layouts, &declaration.symbol, |layout| &layout.symbol)?
        .ok_or(E::MissingReference)?;
    assert!(k.equal(&layout.slots[0].kind, &FrameSlotKindV1::Value(node.id))?);
    assert!(k.equal(&declaration.body, &inputs().declarations[0].body)?);
    assert!(k.equal(&node.shape, &TypeShape::Scalar(ScalarKind::Bool))?);
    Ok(node)
}

#[test]
fn same_and_moved_owner_lend_checked_metadata_without_borrowing_the_work_lifetime() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepared(&request, &mut owner);
    let before = owner.performed();
    let original_work = std::ptr::from_ref(&owner.work);
    let node = view
        .with_checked_metadata(
            &mut owner,
            |r, c, l, k| {
                assert!(std::ptr::eq(k.work, original_work));
                inspect(r, c, l, k)
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    assert!(owner.performed() > before);
    let mut moved = owner;
    moved.unit().unwrap();
    let before = moved.performed();
    let moved_work = std::ptr::from_ref(&moved.work);
    let again = view
        .with_checked_metadata(
            &mut moved,
            |r, c, l, k| {
                assert!(std::ptr::eq(k.work, moved_work));
                inspect(r, c, l, k)
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    assert!(moved.performed() > before);
    moved.poll().unwrap();
    assert!(std::ptr::eq(node, again));
    assert_eq!(node.id, TypeId(17));
}

#[test]
fn fresh_and_independently_bound_mixed_owners_never_observe_metadata() {
    let request = request();
    let replacement = request.clone();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepared(&request, &mut owner);
    for other_request in [&request, &replacement] {
        for bind_other in [false, true] {
            let mut other = SourceTargetWorkV1::new(other_request, &control, None).unwrap();
            let _other_view = bind_other.then(|| prepared(other_request, &mut other));
            let observed = Cell::new(false);
            let error = view
                .with_checked_metadata(
                    &mut other,
                    |_, _, _, _| {
                        observed.set(true);
                        Ok::<_, E>(())
                    },
                    super::super::super::assembly::admission::source::mapped,
                )
                .unwrap_err();
            assert!(matches!(
                error,
                SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::ContractMismatch,
                    ..
                })
            ));
            assert!(!observed.get());
        }
    }
    view.with_checked_metadata(
        &mut owner,
        inspect,
        super::super::super::assembly::admission::source::mapped,
    )
    .unwrap();
}

fn terminal(state: RenderControlStateV1) -> SourceTypeRenderErrorV1 {
    match state {
        RenderControlStateV1::Cancelled => SourceTypeRenderErrorV1::Cancelled,
        RenderControlStateV1::Invalidated => SourceTypeRenderErrorV1::Invalidated,
        RenderControlStateV1::Continue => panic!("expected a terminal fixture state"),
    }
}

#[test]
fn pending_and_latched_terminal_block_callback_observation() {
    let request = request();
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let view = prepared(&request, &mut owner);
        let observed = Cell::new(false);
        probe.0.set(stop);
        let attempt = |owner: &mut SourceTargetWorkV1<'_, '_>| {
            view.with_checked_metadata(
                owner,
                |_, _, _, _| {
                    observed.set(true);
                    Ok::<_, E>(())
                },
                super::super::super::assembly::admission::source::mapped,
            )
        };
        assert_eq!(attempt(&mut owner).unwrap_err(), terminal(stop));
        let polls = probe.1.get();
        probe.0.set(if stop == RenderControlStateV1::Cancelled {
            RenderControlStateV1::Invalidated
        } else {
            RenderControlStateV1::Cancelled
        });
        assert_eq!(attempt(&mut owner).unwrap_err(), terminal(stop));
        assert!(!observed.get());
        assert_eq!(probe.1.get(), polls);
    }
}

#[test]
fn final_poll_and_pending_rejection_preserve_callback_stop() {
    let request = request();
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        for reject in [false, true] {
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            let view = prepared(&request, &mut owner);
            let error = view
                .with_checked_metadata(
                    &mut owner,
                    |r, c, l, k| {
                        inspect(r, c, l, k)?;
                        probe.0.set(stop);
                        if reject { Err(E::GraphInvalid) } else { Ok(()) }
                    },
                    super::super::super::assembly::admission::source::mapped,
                )
                .unwrap_err();
            assert_eq!(error, terminal(stop));
            probe.0.set(RenderControlStateV1::Continue);
            assert_eq!(owner.poll().unwrap_err(), terminal(stop));
        }
    }
}

#[test]
fn in_callback_first_terminal_survives_resource_error_mapping() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepared(&request, &mut owner);
    let error = view
        .with_checked_metadata(
            &mut owner,
            |r, c, l, k| {
                inspect(r, c, l, k)?;
                probe.0.set(RenderControlStateV1::Cancelled);
                assert_eq!(
                    k.work.poll().unwrap_err(),
                    SourceTypeRenderErrorV1::Cancelled
                );
                probe.0.set(RenderControlStateV1::Invalidated);
                k.unit()
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap_err();
    assert_eq!(error, SourceTypeRenderErrorV1::Cancelled);
    assert_eq!(
        owner.poll().unwrap_err(),
        SourceTypeRenderErrorV1::Cancelled
    );
}

#[test]
fn callback_cannot_reset_cumulative_work_or_raise_a_tightened_ceiling() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepared(&request, &mut owner);
    let before = owner.performed();
    let remaining = 64;
    owner.tighten_steps(before + remaining).unwrap();
    let completed = Cell::new(0);
    let error = view
        .with_checked_metadata(
            &mut owner,
            |_, _, _, k| {
                assert!(k.work.performed() >= before);
                for _ in 0..=remaining {
                    k.unit()?;
                    completed.set(completed.get() + 1);
                }
                Ok::<_, E>(())
            },
            super::super::super::assembly::admission::source::mapped,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        })
    ));
    assert!(completed.get() > 0 && completed.get() < remaining + 1);
    assert_eq!(owner.performed(), before + remaining);
    owner.tighten_steps(request.limits.steps).unwrap();
    let observed = Cell::new(false);
    assert!(
        view.with_checked_metadata(
            &mut owner,
            |_, _, _, _| {
                observed.set(true);
                Ok::<_, E>(())
            },
            super::super::super::assembly::admission::source::mapped
        )
        .is_err()
    );
    assert!(!observed.get());
    assert_eq!(owner.performed(), before + remaining);
}

#[test]
fn consumer_error_mapping_remains_owned_by_the_callback_caller() {
    let request = request();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let view = prepared(&request, &mut owner);
    let error = view
        .with_checked_metadata(
            &mut owner,
            |r, c, l, k| {
                inspect(r, c, l, k)?;
                Err::<(), _>(TargetBindingReadErrorV1::SignatureMismatch)
            },
            |error| {
                assert_eq!(error, TargetBindingReadErrorV1::SignatureMismatch);
                RenderRejected {
                    code: RenderRejectCode::GraphInvalid,
                    issue: ValidationIssue::Kind,
                    diagnostics: vec![],
                }
            },
        )
        .unwrap_err();
    assert!(matches!(
        error,
        SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::GraphInvalid,
            issue: ValidationIssue::Kind,
            ..
        })
    ));
}
