#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
use fixture::*;
use lwy_codegen::semantic::{
    render_control::*, request::*, target_binding_plan::*, target_resource::*,
};
use std::cell::Cell;

// The caller owns its original DTO; dispose its test tree without using the library owner.
fn drain(mut value: DeclType) {
    loop {
        match value {
            DeclType::Tuple(mut values) if values.len() == 1 => value = values.pop().unwrap(),
            _ => break,
        }
    }
}
fn nested(mut value: DeclType) -> DeclType {
    for _ in 0..2048 {
        value = DeclType::Tuple(vec![value]);
    }
    value
}
#[test]
fn deep_key_success_and_validation_failure_dispose_without_recursive_stack_growth() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let (mut request, _, _) = baseline::fixture(None);
            request.limits.steps = 20_000_000;
            request.limits.artifact_bytes = 4_000_000;
            let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 256,
            };
            for terminal in [ty("Int32"), DeclType::Parameter(0)] {
                let invalid = matches!(terminal, DeclType::Parameter(_));
                let mut key = key();
                key.signature.returns = nested(terminal);
                let mut work = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                let result = encode_concrete_binding_key_with_work_v1(&request, &key, &mut work);
                drain(std::mem::replace(&mut key.signature.returns, ty("Int32")));
                if invalid {
                    assert!(matches!(result, Err(SourceTypeRenderErrorV1::Rejected(_))));
                } else {
                    assert!(result.unwrap().starts_with(b"{\"operation\":"));
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
