#[path = "target-resource-support/mod.rs"]
mod baseline;
#[path = "semantic-binding-fixtures/mod.rs"]
mod fixture;
#[path = "semantic-binding-fixtures/syntax.rs"]
mod syntax_fixture;
use fixture::*;
use lwy_codegen::semantic::{
    graph::*, render_control::*, target_binding_plan::*, target_resource::*,
};
use std::cell::Cell;
use syntax_fixture::SyntaxFixture;
#[test]
fn all_four_syntax_rules_and_empty_constructors_use_real_body_and_resource_joins() {
    for (rule, empty) in [
        (SyntaxRuleV1::FormatInterpolate, false),
        (SyntaxRuleV1::ArrayConstruct, false),
        (SyntaxRuleV1::ArrayConstruct, true),
        (SyntaxRuleV1::TupleConstruct, false),
        (SyntaxRuleV1::TupleConstruct, true),
        (SyntaxRuleV1::TupleProject, false),
    ] {
        let f = SyntaxFixture::new(rule, empty);
        f.with_inputs(|inputs|{let probe=Probe(Cell::new(RenderControlStateV1::Continue),Cell::new(0));let control=SourceRenderControlV1{probe:&probe,max_work_between_polls:256};let mut work=SourceTargetWorkV1::new(&f.request,&control,None).unwrap();let artifact=target_binding_plan_with_work_v1(&f.request,&f.plan,inputs,"binding.json",&mut work).unwrap();let reference=syntax_fixture::reference(&artifact);let reader=read_target_binding_plan_v1(&artifact.bytes,&TargetBindingAdmissionV1{artifact:&reference,limits:&f.request.limits,inputs}).unwrap();assert!(matches!(reader.plan().instances[0].key.operation,OperationIdentityV1::SyntaxFinite{rule:actual,..} if actual==rule));assert!(matches!(reader.plan().instances[0].signature_basis,SignatureBasisV1::CheckedSyntax));assert_eq!(reader.plan().instances[0].visibility,lwy_codegen::semantic::target_types::TargetVisibilityV1::CompilerPrivate);});
    }
}
#[test]
fn syntax_cannot_invent_a_declaration_change_its_basis_or_tuple_index() {
    let f = SyntaxFixture::new(SyntaxRuleV1::TupleProject, false);
    f.with_inputs(|inputs| {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 256,
        };
        for index in 0..5 {
            let mut candidate = f.plan.clone();
            let instance = &mut candidate.instances[0];
            match index {
                0 => {
                    instance.key.operation = OperationIdentityV1::Declaration(symbol(
                        "invented",
                        DeclarationKind::Function,
                    ))
                }
                1 => instance.key.finite_call = FiniteCallV1::TupleProject(0),
                2 => {
                    instance.key.arguments[1] =
                        lwy_codegen::semantic::request::DeclArgument::Length(0)
                }
                3 => {
                    instance.signature_basis = SignatureBasisV1::DeclarationSignature(
                        instance.normalized_signature.clone(),
                    )
                }
                _ => {
                    let OperationIdentityV1::SyntaxFinite { basis, .. } =
                        &mut instance.key.operation
                    else {
                        unreachable!()
                    };
                    basis.intrinsic_rules = Some(SourceResourceRefV1 {
                        path: "invented.json".into(),
                        content: digest(b"invented"),
                    });
                }
            }
            let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
            assert!(
                validate_target_binding_plan_with_work_v1(
                    &f.request,
                    &candidate,
                    inputs,
                    "binding.json",
                    &mut work
                )
                .is_err()
            );
        }
    });
}
#[test]
fn changed_format_holes_literals_and_specs_change_the_full_key() {
    let f = SyntaxFixture::new(SyntaxRuleV1::FormatInterpolate, false);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue), Cell::new(0));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 256,
    };
    let mut work = SourceTargetWorkV1::new(&f.request, &control, None).unwrap();
    let original = &f.plan.instances[0].key;
    let expected =
        encode_concrete_binding_key_with_work_v1(&f.request, original, &mut work).unwrap();
    for i in 0..3 {
        let mut changed = original.clone();
        let FiniteCallV1::Format(plan) = &mut changed.finite_call else {
            unreachable!()
        };
        match i {
            0 => plan.segments[0] = FormatSegmentV1::Literal("B ".into()),
            1 => plan.segments.push(FormatSegmentV1::Hole {
                argument: 0,
                spec: FormatSpec::Default,
            }),
            _ => {
                plan.segments[1] = FormatSegmentV1::Hole {
                    argument: 0,
                    spec: FormatSpec::Integer {
                        radix: 16,
                        case: LetterCase::Upper,
                    },
                }
            }
        };
        assert_ne!(
            expected,
            encode_concrete_binding_key_with_work_v1(&f.request, &changed, &mut work).unwrap()
        );
    }
}

#[test]
fn bound_preparation_covers_four_syntax_rules_and_both_empty_constructors() {
    for (rule, empty) in [
        (SyntaxRuleV1::FormatInterpolate, false),
        (SyntaxRuleV1::ArrayConstruct, false),
        (SyntaxRuleV1::ArrayConstruct, true),
        (SyntaxRuleV1::TupleConstruct, false),
        (SyntaxRuleV1::TupleConstruct, true),
        (SyntaxRuleV1::TupleProject, false),
    ] {
        let f = SyntaxFixture::new(rule, empty);
        f.with_inputs(|inputs| assert_prepared(&f.request, &f.plan, inputs, &f.projection));
    }
}
