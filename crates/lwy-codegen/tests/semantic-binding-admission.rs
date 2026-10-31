#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
#[path = "semantic-binding-fixtures/plan.rs"]
mod plan_fixture;
#[path = "semantic-binding-fixtures/syntax.rs"]
mod syntax_fixture;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, target_binding_plan::*, target_resource::*,
};
use plan_fixture::*;
use std::cell::Cell;
use syntax_fixture::SyntaxFixture;
#[test]
fn a_type_signature_and_false_static_flag_never_create_a_callable_disposition() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let source = BuiltinSourceRef::Symbol(symbol("Bool", DeclarationKind::BuiltinType));
        let mut sig = signature();
        sig.parameters.clear();
        sig.returns = ty("Bool");
        let row = LeafDispositionV1 {
            leaf: "T/01".into(),
            source: source.clone(),
            semantics: f.request.graph.semantics.clone(),
            disposition: LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::Type),
            requirements: vec![],
            origin: OriginId(1),
        };
        let mut expected = f.plan.index.clone();
        expected.push(row);
        let mut candidate = f.plan.clone();
        candidate.index = expected.clone();
        let leaves = expected.iter().map(|r| r.leaf.clone()).collect::<Vec<_>>();
        let raw = [
            inputs.builtins[0],
            BindingBuiltinInputV1 {
                leaf: "T/01",
                source: &source,
                category: BindingBuiltinCategoryV1::Type,
                static_only: false,
                signature: Some(&sig),
                semantics: &f.request.graph.semantics,
                requirements: &[],
            },
        ];
        let mut context = *inputs;
        context.index = &expected;
        context.catalogue_leaves = &leaves;
        context.grammar_leaves = &leaves;
        context.builtins = &raw;
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        validate_target_binding_plan_with_work_v1(
            &f.request,
            &candidate,
            &context,
            "binding.json",
            &mut work,
        )
        .unwrap();
        let mut bad_expected = expected.clone();
        bad_expected[1].disposition = LeafDispositionKindV1::CallableTemplate {
            declaration: symbol("Bool", DeclarationKind::BuiltinType),
            signature: sig.clone(),
        };
        candidate.index = bad_expected.clone();
        context.index = &bad_expected;
        assert!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &candidate,
                &context,
                "binding.json",
                &mut work
            )
            .is_err()
        );
    });
}
#[test]
fn controlled_output_latches_a_stop_observed_at_the_first_read_poll() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        let owner = validate_target_binding_plan_with_work_v1(
            &f.request,
            &f.plan,
            inputs,
            "binding.json",
            &mut work,
        )
        .unwrap();
        probe.0.set(RenderControlStateV1::Cancelled);
        assert!(matches!(
            owner.read(&control),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            owner.read(&control),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
        let polls = probe.1.get();
        drop(owner);
        assert_eq!(probe.1.get(), polls);
    });
}
#[test]
fn strict_wire_rejects_duplicate_unknown_and_noncanonical_fields_under_matching_test_admission() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        let artifact = target_binding_plan_with_work_v1(
            &f.request,
            &f.plan,
            inputs,
            "binding.json",
            &mut work,
        )
        .unwrap();
        let text = String::from_utf8(artifact.bytes.clone()).unwrap();
        for bytes in [
            format!("{{\"unknown\":null,{}", &text[1..]),
            text.replacen("\"major\":\"1\"", "\"major\":\"01\"", 1),
            text.replacen("\"major\":\"1\"", "\"major\":1", 1),
            text.replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1),
            text.replacen("\"Declaration\"", "\"UnknownOperation\"", 1),
        ] {
            let mut admission = reference(&artifact);
            admission.bytes = bytes.len() as u64;
            admission.content = digest(bytes.as_bytes());
            assert!(matches!(
                read_target_binding_plan_v1(
                    bytes.as_bytes(),
                    &TargetBindingAdmissionV1 {
                        artifact: &admission,
                        limits: &f.request.limits,
                        inputs
                    }
                ),
                Err(TargetBindingReadErrorV1::Resource(
                    TargetResourceReadErrorV1::Encoding
                ))
            ));
        }
        let admission = reference(&artifact);
        let mut limits = f.request.limits.clone();
        limits.steps = 1;
        assert!(matches!(
            read_target_binding_plan_v1(
                &artifact.bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &admission,
                    limits: &limits,
                    inputs
                }
            ),
            Err(TargetBindingReadErrorV1::Resource(
                TargetResourceReadErrorV1::Limit
            ))
        ));
    });
}
struct Changed<'a> {
    parent: &'a dyn TargetArtifactBytesV1,
    bytes: Vec<u8>,
}
impl TargetArtifactBytesV1 for Changed<'_> {
    fn get(&self, path: &str) -> Option<&[u8]> {
        if path == "fixture.ts" {
            Some(&self.bytes)
        } else {
            self.parent.get(path)
        }
    }
}
#[test]
fn changed_actual_declaration_bytes_cannot_hide_behind_a_previously_admitted_resource() {
    let f = PlanFixture::new(false);
    f.with_inputs(|inputs| {
        let mut bytes = inputs.artifacts.get("fixture.ts").unwrap().to_vec();
        bytes[0] = b'!';
        let changed = Changed {
            parent: inputs.artifacts,
            bytes,
        };
        let mut context = *inputs;
        context.artifacts = &changed;
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        assert!(matches!(
            validate_target_binding_plan_with_work_v1(
                &f.request,
                &f.plan,
                &context,
                "binding.json",
                &mut work
            ),
            Err(SourceTypeRenderErrorV1::Rejected(_))
        ));
    });
}
#[test]
fn request_local_renumbering_keeps_symbols_but_requires_a_new_binding_plan() {
    let f = SyntaxFixture::new(SyntaxRuleV1::ArrayConstruct, false);
    let old = f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
        target_binding_plan_with_work_v1(&f.request, &f.plan, inputs, "binding.json", &mut work)
            .unwrap()
    });
    let mut new = SyntaxFixture::new(SyntaxRuleV1::ArrayConstruct, false);
    for node in &mut new.request.graph.nodes {
        node.id.0 += 200;
        if let TypeShape::Array { element, .. } = &mut node.shape {
            element.0 += 200;
        }
    }
    new.request.graph.roots[0].0 += 200;
    for symbol in &mut new.types.rendered.symbols {
        symbol.key.ty.0 += 200;
    }
    for operation in &mut new.types.api.operations {
        operation.type_id.0 += 200;
        if let lwy_codegen::semantic::target_types::TargetTypeRefV1::Graph(id) =
            &mut operation.signature.returns
        {
            id.0 += 200;
        }
    }
    for (_, reference) in &mut new.maps {
        if let lwy_codegen::semantic::target_types::TargetTypeRefV1::Graph(id) = reference {
            id.0 += 200;
        }
    }
    for role in &mut new.plan.instances[0].roles {
        for p in &mut role.signature.parameters {
            if let BindingParameterV1::Source {
                r#type: lwy_codegen::semantic::target_types::TargetTypeRefV1::Graph(id),
                ..
            } = p
            {
                id.0 += 200;
            }
        }
        if let BindingReturnV1::Call {
            result: lwy_codegen::semantic::target_types::TargetTypeRefV1::Graph(id),
            ..
        } = &mut role.signature.returns
        {
            id.0 += 200;
        }
    }
    new.projection.binding.request.generation += 1;
    new.plan.binding = new.projection.binding.clone();
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let closure = target_definition_closure_v1(
        &new.request,
        &new.types.api,
        &TargetResourceInputsV1 {
            declarations: new.projection.declarations.clone(),
            support_types: vec![],
        },
        &control,
    )
    .unwrap();
    new.projection.definitions = closure.definitions;
    new.projection.type_map = closure.type_map;
    new.with_inputs(|inputs| {
        let mut work = SourceTargetWorkV1::new(&new.request, &control, None).unwrap();
        let next = target_binding_plan_with_work_v1(
            &new.request,
            &new.plan,
            inputs,
            "binding.json",
            &mut work,
        )
        .unwrap();
        assert_ne!(old.bytes, next.bytes);
        assert_eq!(
            f.plan.instances[0].selection.target,
            new.plan.instances[0].selection.target
        );
        let admission = reference(&old);
        assert!(matches!(
            read_target_binding_plan_v1(
                &old.bytes,
                &TargetBindingAdmissionV1 {
                    artifact: &admission,
                    limits: &new.request.limits,
                    inputs
                }
            ),
            Err(TargetBindingReadErrorV1::Resource(
                TargetResourceReadErrorV1::RequestMismatch
            ))
        ));
    });
}
