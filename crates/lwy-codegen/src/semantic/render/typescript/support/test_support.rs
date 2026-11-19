//! Synthetic metadata only; these helpers confer no source or runtime authority.
use crate::semantic::{graph::*, render_control::*, request::*, target_types::*};
pub(in crate::semantic::render::typescript) struct Continue;
impl RenderControlProbeV1 for Continue {
    fn poll(&self) -> RenderControlStateV1 {
        RenderControlStateV1::Continue
    }
}
pub(in crate::semantic::render::typescript) fn revision(component: &str) -> Revision {
    Revision {
        component: component.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("1".repeat(64)),
    }
}
pub(in crate::semantic::render::typescript) fn frame() -> RenderSymbolId {
    RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: "synthetic".into(),
                version: SemVersion {
                    major: 1,
                    minor: 0,
                    patch: 0,
                    prerelease: None,
                    build: None,
                },
                source: Digest("2".repeat(64)),
            },
            path: vec!["fixture".into()],
        },
        declaration_path: vec!["Frame".into()],
        kind: DeclarationKind::Record,
        occurrence: None,
    }
}
pub(in crate::semantic::render::typescript) fn signature() -> DeclSignature {
    DeclSignature {
        type_parameters: vec![],
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters: vec![],
        returns: DeclType::Tuple(vec![]),
        return_ownership: ReturnOwnership::Value,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn package() -> NativePackageRef {
    NativePackageRef {
        ecosystem: PackageEcosystemV1::Npm,
        identity: "synthetic".into(),
        version: "1.0.0".into(),
        content: Digest("3".repeat(64)),
        public_entry: "synthetic".into(),
    }
}
pub(in crate::semantic::render::typescript) fn with_type_view(
    request: &TypeEmissionRequest,
    control: &SourceRenderControlV1<'_>,
    run: impl FnOnce(
        &crate::semantic::target_resource::PreparedTargetTypeViewV1,
        &mut crate::semantic::target_resource::SourceTargetWorkV1<'_, '_>,
    ),
) {
    with_assembly(request, control, |options, validation, owner| {
        let view = crate::semantic::target_resource::prepare_target_type_view_with_work_v1(
            request, options, validation, owner,
        )
        .unwrap();
        run(&view, owner);
    });
}
pub(in crate::semantic::render::typescript) fn with_assembly(
    request: &TypeEmissionRequest,
    control: &SourceRenderControlV1<'_>,
    run: impl FnOnce(
        &crate::semantic::target_resource::TargetTypeAssemblyOptionsV1<'_>,
        &crate::semantic::validate::RenderValidationContext,
        &mut crate::semantic::target_resource::SourceTargetWorkV1<'_, '_>,
    ),
) {
    use crate::semantic::{target_resource::*, validate::*};
    let structural = TargetRenderOptionsV1 {
        package: TargetPackagePlanV1 {
            profile: ProfileId {
                id: "synthetic".into(),
                revision: revision("profile"),
            },
            package: package(),
            module_roots: vec![],
            dependencies: vec![],
            symbol_limit: 1000,
        },
        bindings: vec![],
        opaque: vec![],
        layouts: vec![],
    };
    let binding = TargetRequestBindingV1 {
        request: RequestInstanceV1 {
            authority: "synthetic".into(),
            instance: "00112233445566778899aabbccddeeff".into(),
            generation: 1,
        },
        compiler: revision("compiler"),
        design_contract: revision("design"),
        projection_contract: revision("projection"),
        semantics: request.graph.semantics.clone(),
        profile: revision("profile"),
        inputs: vec![],
    };
    let inputs = TargetResourceInputsV1 {
        declarations: vec![],
        support_types: vec![],
    };
    let validation = RenderValidationContext {
        semantics: request.graph.semantics.clone(),
        opaque_declarations: vec![],
    };
    let mut owner = SourceTargetWorkV1::new(request, control, None).unwrap();
    run(
        &TargetTypeAssemblyOptionsV1 {
            internal_hasher: None,
            structural: &structural,
            binding: &binding,
            resource_inputs: &inputs,
        },
        &validation,
        &mut owner,
    );
}
