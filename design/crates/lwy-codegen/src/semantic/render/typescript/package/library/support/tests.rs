//! Representation classification is bounded and retains affine success edges.
use super::*;
use crate::semantic::render::typescript::support::test_support::{Continue, frame};
use crate::semantic::render::typescript::text::tests::request;
use crate::semantic::render_control::*;
use crate::semantic::target_resource::SupportTypeDefinitionV1;

fn library(name: &str) -> TargetTypeRefV1 {
    let mut declaration = frame();
    declaration.kind = DeclarationKind::Alias;
    declaration.declaration_path = vec![name.into()];
    TargetTypeRefV1::Library {
        declaration,
        arguments: vec![],
    }
}

#[test]
fn library_success_envelopes_do_not_erase_an_original_affine_graph_value() {
    let mut request = request();
    request.graph.nodes = vec![
        TypeNode {
            id: TypeId(1),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Scalar(ScalarKind::Unit),
        },
        TypeNode {
            id: TypeId(2),
            origin: OriginId(1),
            derives: vec![],
            shape: TypeShape::Task {
                success: TypeId(1),
                error: TypeId(1),
            },
        },
    ];
    let inner = library("TaskResult");
    let outer = library("OptionalTaskResult");
    let definitions = [
        SupportTypeDefinitionV1 {
            reference: outer.clone(),
            origin: OriginId(1),
            derives: vec![],
            shape: S::Option(inner.clone()),
        },
        SupportTypeDefinitionV1 {
            reference: inner.clone(),
            origin: OriginId(1),
            derives: vec![],
            shape: S::Result {
                ok: TargetTypeRefV1::Graph(TypeId(2)),
                error: TargetTypeRefV1::Graph(TypeId(1)),
            },
        },
    ];
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(!affine_success(&TargetTypeRefV1::Graph(TypeId(1)), &definitions, &mut owner).unwrap());
    assert!(affine_success(&outer, &definitions, &mut owner).unwrap());
    let names = [TypeName {
        reference: &outer,
        local: "Envelope",
    }];
    let ports = NativeNamespaces {
        runtime: "Runtime",
        values: "Values",
        standard: "Standard",
    };
    let mut tokens = Tokens::new();
    assert!(matches!(
        declaration(
            &mut tokens,
            &definitions[0],
            &names,
            &definitions,
            &ports,
            &mut owner
        ),
        Err(SourceTypeRenderErrorV1::Rejected(_))
    ));
}

#[test]
fn a_productive_library_success_cycle_does_not_invent_an_affine_terminal() {
    let request = request();
    let reference = library("RecursiveOption");
    let definitions = [SupportTypeDefinitionV1 {
        reference: reference.clone(),
        origin: OriginId(1),
        derives: vec![],
        shape: S::Option(reference.clone()),
    }];
    let probe = Continue;
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(!affine_success(&reference, &definitions, &mut owner).unwrap());
}
