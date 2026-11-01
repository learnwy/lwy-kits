//! A valid executable Unit packet cannot publish when Make is removed from both tables.
use super::*;

#[test]
fn public_unit_make_cannot_disappear_from_the_executable_package() {
    super::unit::unit_fixture(|request, options, validation| {
        let body = GeneratedBodyPreInputsV1 {
            definitions: &[],
            ..*options.body
        };
        let options = TargetGeneratedBoundRenderOptionsV1 {
            bound: options.bound,
            body: &body,
        };
        let error = match render_typescript_generated_bound_v1(request, &options, validation) {
            Err(error) => error,
            Ok(_) => panic!("Unit Make omission published"),
        };
        assert_eq!(error.code, RenderRejectCode::GraphInvalid);
        assert_eq!(error.diagnostics[0].origin, Some(OriginId(1)));
    });
}
