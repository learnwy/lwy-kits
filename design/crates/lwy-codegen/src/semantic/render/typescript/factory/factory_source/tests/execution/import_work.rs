//! Ordinary rows in the production import filter consume the original work owner.
use super::*;
use crate::semantic::render::typescript::{
    actual_signature::materialize_plan,
    native_members::{NativeMemberPlan, NativeRecipe},
    signature_plan::{ReferencePlan, SignaturePlan},
};
use std::cell::Cell;

struct StopAfter(Cell<Option<u32>>);
impl RenderControlProbeV1 for StopAfter {
    fn poll(&self) -> RenderControlStateV1 {
        match self.0.get() {
            Some(0) => RenderControlStateV1::Cancelled,
            Some(left) => {
                self.0.set(Some(left - 1));
                RenderControlStateV1::Continue
            }
            None => RenderControlStateV1::Continue,
        }
    }
}

#[test]
fn ordinary_import_filter_observes_remaining_budget_and_sticky_cancellation() {
    fixture(|input, preparation| {
        let mut plans = Vec::new();
        for _ in 0..32 {
            plans.push(NativeMemberPlan {
                receiver: TypeId(1),
                helper: input.entries[0].adapters.direct().unwrap().helpers[0].binding,
                recipe: NativeRecipe::Compare {
                    order: ReferencePlan::Graph(TypeId(1)),
                },
                signature: materialize_plan(
                    &SignaturePlan {
                        parameters: vec![],
                        returns: ReferencePlan::Graph(TypeId(1)),
                        return_ownership: ReturnOwnership::Value,
                    },
                    preparation,
                )
                .unwrap(),
                representations: vec![],
            });
        }
        let input = FactoryInput {
            native_members: &plans,
            ..*input
        };
        let request = preparation.request();
        let probe = StopAfter(Cell::new(None));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        assert!(
            !crate::semantic::render::typescript::factory::factory_source::syntax::private_hasher(
                &input,
                &input.types[0],
                &mut owner
            )
            .unwrap()
        );

        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        owner.tighten_steps(2).unwrap();
        assert!(matches!(
            crate::semantic::render::typescript::factory::factory_source::syntax::private_hasher(
                &input,
                &input.types[0],
                &mut owner
            ),
            Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                code: RenderRejectCode::Limit,
                ..
            }))
        ));
        assert!(owner.unit().is_err());

        let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
        probe.0.set(Some(2));
        let before = owner.performed();
        assert!(matches!(
            crate::semantic::render::typescript::factory::factory_source::syntax::private_hasher(
                &input,
                &input.types[0],
                &mut owner
            ),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
        assert!(owner.performed() - before <= 3 * u64::from(control.max_work_between_polls));
        probe.0.set(None);
        assert!(matches!(
            owner.unit(),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
    });
}
