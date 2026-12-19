//! Package placement consumes real emitted ABI and measures final UTF-8 spans.
use super::super::super::super::role_text::{RuntimeNames, TypeName};
use super::*;
use crate::semantic::render::typescript::batch::binding_batch::{self, BindingBatchInput};
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, target_binding_plan::*,
    target_resource::wire::closed_wire::Cleanup, target_types::*,
};

#[test]
fn repeated_batches_join_real_modules_once_and_keep_actual_signatures_and_spans() {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.steps = 10_000_000;
    request.limits.artifact_bytes = 100_000;
    request.limits.artifact_files = 2;
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let signature = signature();
    let key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(frame()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    let source = TargetTypeRefV1::Graph(TypeId(2));
    let result = TargetTypeRefV1::Graph(TypeId(3));
    let parameters = [TargetParameterV1 {
        r#type: source.clone(),
        ownership: Ownership::Borrow,
    }];
    let operation = BindingOperationInputV1 {
        leaf: "synthetic/leaf",
        key: &key,
        signature: &signature,
        visibility: TargetVisibilityV1::Public,
        parameters: &parameters,
        result: &result,
        control: None,
        requirements: &[],
        runtime_required: false,
        accepts_callable: false,
    };
    let types = [
        TypeName {
            reference: &source,
            local: "Input",
        },
        TypeName {
            reference: &result,
            local: "Output",
        },
    ];
    let runtime = RuntimeNames {
        context: "Context",
        call: "Call",
        action: "Action",
        cleanup: "Cleanup",
    };
    let left = vec!["left".into()];
    let right = vec!["right".into()];
    let left_path = "left.d.ts".to_owned();
    let right_path = "right.d.ts".to_owned();
    let prefix = [
        TypeScriptTokenV1::CompilerSyntax("declare const prefix:"),
        TypeScriptTokenV1::StringLiteral("π🦀"),
        TypeScriptTokenV1::CompilerSyntax(";\n"),
    ];
    let mut modules = [
        BindingModule {
            module: &left,
            path: &left_path,
            imports: Some(&prefix),
        },
        BindingModule {
            module: &right,
            path: &right_path,
            imports: Some(&prefix),
        },
    ];
    let mut output = TypeDraft::empty(Cleanup::new(0).unwrap());
    let mut actual = Vec::new();
    for (index, (module, name)) in [(&left, "first"), (&right, "second"), (&left, "third")]
        .into_iter()
        .enumerate()
    {
        let placements = [BindingRoleV1 {
            role: BindingRoleKindV1::Call,
            target: TargetSymbol {
                package: package(),
                module: module.clone(),
                name: name.into(),
                kind: TargetSymbolKindV1::Function,
            },
            abi: BoundaryAbi::LanguageModule {
                contract: revision("language"),
            },
            // A copied candidate signature would disagree with the real syntax.
            signature: BindingEntrySignatureV1 {
                context: BindingEntryContextV1::Call,
                parameters: vec![],
                returns: BindingReturnV1::FrameAction,
            },
        }];
        let batch = binding_batch::emit(
            &BindingBatchInput {
                operation: &operation,
                convention: TargetConventionV1::Leaf,
                placements: &placements,
                origin: OriginId(index as u64 + 1),
                path: &left_path,
                types: &types,
                runtime: &runtime,
                frame: None,
                imports: &[],
            },
            &mut owner,
        )
        .unwrap();
        let emitted = collect(batch, &mut modules, &mut output, &mut owner).unwrap();
        for symbol in &emitted.symbols {
            assert_eq!(symbol.target.module, *module);
            assert_eq!(symbol.target.name, name);
        }
        actual.push(emitted);
    }
    assert!(modules.iter().all(|module| module.imports.is_none()));
    let output = output.read();
    for emitted in &actual {
        for record in emitted.declarations.records(&mut owner).unwrap() {
            let file = output
                .rendered
                .files
                .iter()
                .find(|file| file.path == record.symbol.artifact)
                .unwrap();
            let text = std::str::from_utf8(&file.bytes).unwrap();
            assert_eq!(text.matches("declare const prefix:").count(), 1);
            let body =
                &file.bytes[record.declaration_start as usize..record.declaration_end as usize];
            let expected = format!(
                "export declare function {}(c:Context,p0:Input):Call<Output>;\n",
                record.symbol.name
            );
            assert_eq!(body, expected.as_bytes());
            let BindingArtifactDeclarationV1::Role(role) = record.declaration else {
                panic!("actual role")
            };
            assert!(
                matches!(&role.signature.returns, BindingReturnV1::Call { result: actual, ownership: ReturnOwnership::Value } if actual == &result)
            );
            assert_eq!(record.origin, emitted.symbols[0].origin);
            assert!(
                output
                    .rendered
                    .origins
                    .mappings
                    .iter()
                    .any(|mapping| mapping.artifact == file.path
                        && mapping.artifact_content == file.content
                        && mapping.generated.start == record.declaration_start
                        && mapping.generated.end == record.declaration_end
                        && mapping.origins == [record.origin])
            );
        }
    }
    let left = output
        .rendered
        .files
        .iter()
        .find(|file| file.path == left_path)
        .unwrap();
    assert_eq!(left.origin_ids, [OriginId(1), OriginId(3)]);
    assert_eq!(left.content, owner.digest(&left.bytes).unwrap());
    assert!(actual[2].symbols[0].declaration_start >= actual[0].symbols[0].declaration_end);
}
