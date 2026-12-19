//! Ordinary emitter H: preparation is real, but unused Library bodies issue no resource.
use super::foundation::rejection;
use super::pipeline::{admission, emission};
use crate::semantic;
use crate::semantic::{graph::*, render_control::*, target_resource::*, validate::*};
mod fixture;
mod support;
mod codecs;
#[path = "../../../../tests/semantic_swift/library.rs"]
mod library;
struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
#[test]
fn swift_library_emission_uses_prepared_full_identity_without_publishing_unused_resource() {
    let (request, options, validation, metadata) = library::inputs();
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let binding = support::binding();
    let assembly = TargetTypeAssemblyOptionsV1 {
        structural: &options,
        binding: &binding,
        resource_inputs: &metadata,
        internal_hasher: None,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let prepared =
        prepare_target_type_view_with_work_v1(&request, &assembly, &validation, &mut owner)
            .expect("real public full metadata preparation");
    let output = prepared
        .with_checked_metadata(
            &mut owner,
            |request, _, _, k| {
                admission::validate(request, &options, &metadata.support_types, k)
                    .map_err(rejection::PreparedError::from)?;
                emission::emit(request, &options, &metadata.support_types, &[], k)
                    .map(|output| output.types)
                    .map_err(rejection::PreparedError::from)
            },
            rejection::prepared,
        )
        .expect("actual emitter under original owner");
    assert!(
        !output
            .rendered
            .files
            .iter()
            .any(|file| file.path == "lwy.target-type-resource.v1.json"),
        "unreachable Library bodies do not acquire resource/Source authority"
    );
    for symbol in &output.rendered.symbols {
        assert!(
            request
                .graph
                .nodes
                .iter()
                .any(|node| node.id == symbol.key.ty)
        );
    }
    library::export_if_selected(&output);
    // A same-identity body may not change source access while reusing its Graph owner.
    let mut conflicting = metadata.clone();
    match &mut conflicting.support_types[6].shape {
        SupportTypeShapeV1::Record { fields, .. } => fields[0].visibility = Visibility::Private,
        _ => panic!("record fixture"),
    }
    let conflict = TargetTypeAssemblyOptionsV1 {
        structural: &options,
        binding: &binding,
        resource_inputs: &conflicting,
        internal_hasher: None,
    };
    let mut negative = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(
        matches!(prepare_target_type_view_with_work_v1(&request, &conflict, &validation, &mut negative),
        Err(SourceTypeRenderErrorV1::Rejected(error)) if error.code == RenderRejectCode::GraphInvalid),
        "same identity with changed visibility must fail the graph/identity boundary"
    );
}
