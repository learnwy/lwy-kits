use super::*;
use crate::semantic::cleanup_observer as observer;
use crate::semantic::render::typescript::factory::factory_source::checks::signatures::Signatures;

#[test]
fn signature_vectors_refuse_unfunded_reservation_and_reclaim_stopped_output() {
    for (remaining, admitted) in [(1, false), (2, true)] {
        fixture(|input, owner| {
            owner.tighten_steps(owner.performed() + remaining).unwrap();
            observer::reset();
            let observation = observer::begin();
            let storage = Signatures::reserve(input.entries, input.entries.len(), owner);
            let accepted = storage.is_ok();
            if !accepted {
                assert!(matches!(
                    &storage,
                    Err(SourceTypeRenderErrorV1::Rejected(error))
                        if error.code == RenderRejectCode::Limit
                ));
            }
            drop(storage);
            drop(observation);
            assert_eq!(accepted, admitted);
            assert_eq!(observer::live_delta(), 0);
        });
    }

    let mut cost = 0;
    fixture(|input, owner| {
        let before = owner.performed();
        let output = emit(input, owner).unwrap();
        cost = owner.performed() - before;
        let row = &output.entries[0];
        let ActualFactorySignature::TypeOperation(signature) = output.signature(row) else {
            panic!("emitted type-operation signature");
        };
        assert_eq!(signature.read().returns, TargetTypeRefV1::Graph(TypeId(2)));
    });
    fixture(|input, owner| {
        owner.tighten_steps(owner.performed() + cost - 1).unwrap();
        observer::reset();
        let observation = observer::begin();
        let output = emit(input, owner);
        assert!(matches!(
            &output,
            Err(SourceTypeRenderErrorV1::Rejected(error))
                if error.code == RenderRejectCode::Limit
        ));
        drop(output);
        drop(observation);
        assert_eq!(observer::live_delta(), 0);
    });
}
