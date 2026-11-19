//! T58-R1: independently wide Self must never allocate while a rejected owner drains.
use super::*;
use crate::semantic::target_binding_plan::owner::cleanup_observer as observation;
use crate::semantic::validate::{RenderRejectCode, RenderRejected};

struct StopAfterAdoption(RenderControlStateV1);
impl RenderControlProbeV1 for StopAfterAdoption {
    fn poll(&self) -> RenderControlStateV1 {
        if observation::adoptions() > 0 {
            self.0
        } else {
            RenderControlStateV1::Continue
        }
    }
}
fn fixture() -> (
    DeclSignature,
    ConcreteBindingKeyV1,
    DeclType,
    RenderSymbolId,
    usize,
) {
    let width = 32_768;
    let actual = named(
        "ActualSelf",
        vec![DeclArgument::Type(DeclType::Tuple(
            (0..width).map(|_| DeclType::Tuple(vec![])).collect(),
        ))],
    );
    // Several Self occurrences share one independent actual input. The proposed
    // signature is deliberately small and cannot bound the adopted forest.
    let source = signature(
        DeclType::Tuple(vec![DeclType::SelfType, DeclType::SelfType]),
        DeclType::SelfType,
    );
    let mut concrete = signature(named("Bool", vec![]), named("Bool", vec![]));
    concrete.parameters[0].name = "p0".into();
    let mut operation = symbol("method");
    operation.kind = DeclarationKind::Method;
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(operation.clone()),
        arguments: vec![],
        signature: concrete,
        finite_call: FiniteCallV1::Ordinary,
    };
    (source, key, actual, operation, width)
}
fn input<'a>(operation: &'a RenderSymbolId, actual: &'a DeclType) -> BindingDeclarationInputV1<'a> {
    BindingDeclarationInputV1 {
        declaration: operation,
        formal_order: &[],
        type_arguments: &[],
        length_arguments: &[],
        profile_arguments: &[],
        intrinsic_effects: None,
        self_type: Some(actual),
    }
}
fn ample_request() -> TypeEmissionRequest {
    let mut request = request();
    request.limits.steps = u64::MAX;
    request.limits.artifact_bytes = 8_000_000;
    request
}
#[test]
fn wide_mismatched_self_rejects_without_allocating_during_owned_cleanup() {
    let (source, key, actual, operation, width) = fixture();
    let input = input(&operation, &actual);
    let request = ample_request();
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    observation::reset();
    let result = work.with_wire(
        &request,
        |k| instantiate(&source, &key, &input, "synthetic/method", k),
        super::super::super::super::error::rejected,
    );
    assert!(matches!(
        result,
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::ContractMismatch,
            ..
        }))
    ));
    assert_eq!(observation::adoptions(), 3);
    assert_eq!(observation::widest(), width);
    assert!(observation::disposal_counts().0 > 0);
    assert_eq!(observation::disposal_counts().1, width);
    assert_eq!(
        observation::allocation_counts(),
        (0, 0),
        "rejected adopted Self grew cleanup storage"
    );
    // The borrowed actual Self and original template still belong to the caller.
    assert!(matches!(&actual, DeclType::Named { args, .. }
        if matches!(&args[0], DeclArgument::Type(DeclType::Tuple(values)) if values.len() == width)));
    assert!(matches!(&source.returns, DeclType::SelfType));
}
#[test]
fn stop_after_wide_self_adoption_drains_reserved_storage_and_latches_the_first_stop() {
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let (source, key, actual, operation, width) = fixture();
        let input = input(&operation, &actual);
        let request = ample_request();
        let probe = StopAfterAdoption(stop);
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        observation::reset();
        let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let result = work.with_wire(
            &request,
            |k| instantiate(&source, &key, &input, "synthetic/method", k),
            super::super::super::super::error::rejected,
        );
        match stop {
            RenderControlStateV1::Cancelled => {
                assert!(matches!(result, Err(SourceTypeRenderErrorV1::Cancelled)))
            }
            RenderControlStateV1::Invalidated => {
                assert!(matches!(result, Err(SourceTypeRenderErrorV1::Invalidated)))
            }
            RenderControlStateV1::Continue => unreachable!(),
        }
        assert_eq!(
            observation::adoptions(),
            1,
            "stop was not observed after the actual first adoption"
        );
        assert_eq!(observation::widest(), width);
        assert!(observation::disposal_counts().0 > 0);
        assert_eq!(observation::disposal_counts().1, width);
        assert_eq!(
            observation::allocation_counts(),
            (0, 0),
            "stopped owner allocated while draining"
        );
        // Returning Continue after the observed stop cannot reopen the original ledger.
        observation::reset();
        let later = work.with_wire(
            &request,
            |_| Ok::<_, E>(()),
            super::super::super::super::error::rejected,
        );
        match stop {
            RenderControlStateV1::Cancelled => {
                assert!(matches!(later, Err(SourceTypeRenderErrorV1::Cancelled)))
            }
            RenderControlStateV1::Invalidated => {
                assert!(matches!(later, Err(SourceTypeRenderErrorV1::Invalidated)))
            }
            RenderControlStateV1::Continue => unreachable!(),
        }
    }
}

#[test]
fn insufficient_substitution_admission_stops_before_any_actual_self_is_adopted() {
    let (source, key, actual, operation, _) = fixture();
    let input = input(&operation, &actual);
    let mut request = ample_request();
    request.limits.steps = 100;
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    observation::reset();
    let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let result = work.with_wire(
        &request,
        |k| instantiate(&source, &key, &input, "synthetic/method", k),
        super::super::super::super::error::rejected,
    );
    assert!(matches!(
        result,
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
    assert_eq!(observation::adoptions(), 0);
    assert_eq!(observation::disposal_counts(), (0, 0));
    assert_eq!(observation::allocation_counts(), (0, 0));
}
