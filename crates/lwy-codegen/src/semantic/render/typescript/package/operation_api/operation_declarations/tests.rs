//! Actual ordinary declaration bytes, ownership metadata and module visibility agree.
mod packet;
use crate::semantic::render::typescript::support::test_support::Continue;
use super::*;
use crate::semantic::{
    graph::*, render_control::*, target_resource::SourceTargetWorkV1, target_types::*,
};

fn operation(
    role: ValueOperationRoleV1,
    name: &str,
    parameters: Vec<TargetParameterV1>,
    returns: TargetTypeRefV1,
    visibility: TargetVisibilityV1,
) -> TypeOperationV1 {
    TypeOperationV1 {
        type_id: TypeId(1),
        role,
        member: None,
        target: EmittedSymbol {
            module: vec!["fixture".into()],
            name: name.into(),
            artifact: "fixture.d.ts".into(),
        },
        ownership: parameters
            .iter()
            .map(|parameter| parameter.ownership)
            .collect(),
        return_ownership: ReturnOwnership::Value,
        visibility,
        signature: ConcreteTargetSignatureV1 {
            context: TargetContextV1::Call,
            convention: TargetConventionV1::Leaf,
            parameters,
            returns,
            return_ownership: ReturnOwnership::Value,
        },
    }
}

#[test]
fn ordinary_abi_uses_real_result_names_and_keeps_internal_hash_unexported() {
    let mut request = super::super::super::super::text::tests::request();
    request.limits.artifact_bytes = 100_000;
    request.limits.steps = 10_000_000;
    let control = SourceRenderControlV1 {
        probe: &Continue,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    let boolean = TargetTypeRefV1::Graph(TypeId(1));
    let unit = TargetTypeRefV1::Graph(TypeId(2));
    let hasher = TargetTypeRefV1::Graph(TypeId(3));
    let parameter = |reference: &TargetTypeRefV1| TargetParameterV1 {
        r#type: reference.clone(),
        ownership: Ownership::Borrow,
    };
    let operations = [
        operation(
            ValueOperationRoleV1::Make,
            "makeUnit",
            vec![],
            unit.clone(),
            TargetVisibilityV1::Public,
        ),
        operation(
            ValueOperationRoleV1::Equal,
            "equalBool",
            vec![parameter(&boolean), parameter(&boolean)],
            boolean.clone(),
            TargetVisibilityV1::Public,
        ),
        operation(
            ValueOperationRoleV1::HashInternal,
            "hashBool",
            vec![parameter(&boolean), parameter(&hasher)],
            unit.clone(),
            TargetVisibilityV1::CompilerPrivate,
        ),
    ];
    let declarations = [
        OperationDeclaration {
            operation: &operations[0],
            origin: OriginId(1),
        },
        OperationDeclaration {
            operation: &operations[1],
            origin: OriginId(2),
        },
        OperationDeclaration {
            operation: &operations[2],
            origin: OriginId(3),
        },
    ];
    let types = [
        TypeName {
            reference: &boolean,
            local: "BooleanValue",
        },
        TypeName {
            reference: &unit,
            local: "UnitValue",
        },
        TypeName {
            reference: &hasher,
            local: "Hasher",
        },
    ];
    let runtime = RuntimeNames {
        context: "Context",
        call: "Call",
        action: "Action",
        cleanup: "Cleanup",
    };
    let imports = [
        // H fixture type names only; no generated function body or Source/native
        // issuer is supplied by this observation infrastructure.
        TypeScriptTokenV1::CompilerSyntax(
            "import type {CallContextV1 as Context} from \"@learnwy/app-core/runtime\";import type {Call,Unit as UnitValue} from \"@learnwy/app-core/values\";type BooleanValue=boolean;declare class HHasherFixture{private constructor();private readonly fixture:void;}type Hasher=HHasherFixture;\n",
        ),
        TypeScriptTokenV1::CompilerSyntax("declare const source:"),
        TypeScriptTokenV1::StringLiteral("π🦀"),
        TypeScriptTokenV1::CompilerSyntax(";\n"),
    ];
    let actual = emit(&declarations, &types, &runtime, &imports, &mut owner).unwrap();
    let expected = [
        "export declare function makeUnit(c:Context):Call<UnitValue>;\n",
        "export declare function equalBool(c:Context,p0:BooleanValue,p1:BooleanValue):Call<BooleanValue>;\n",
        "declare function hashBool(c:Context,p0:BooleanValue,p1:Hasher):Call<UnitValue>;\n",
    ];
    for ((binding, expected), declaration) in
        actual.bindings.iter().zip(expected).zip(&declarations)
    {
        assert_eq!(
            &actual.file.bytes
                [binding.declaration_start as usize..binding.declaration_end as usize],
            expected.as_bytes()
        );
        assert_eq!(binding.target, declaration.operation.target);
        assert_eq!(binding.origin, declaration.origin);
        assert!(
            actual
                .mappings
                .iter()
                .any(|mapping| mapping.artifact == actual.file.path
                    && mapping.artifact_content == actual.file.content
                    && mapping.generated
                        == ByteRange {
                            start: binding.declaration_start,
                            end: binding.declaration_end
                        }
                    && mapping.origins == [binding.origin])
        );
    }
    assert!(
        actual
            .bindings
            .windows(2)
            .all(|pair| pair[0].declaration_end <= pair[1].declaration_start)
    );
    assert_eq!(
        actual.file.content,
        owner.digest(&actual.file.bytes).unwrap()
    );
    assert!(
        !std::str::from_utf8(&actual.file.bytes)
            .unwrap()
            .contains("export declare function hashBool")
    );
    assert_eq!(
        actual.file.origin_ids,
        [OriginId(1), OriginId(2), OriginId(3)]
    );
    let prior = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &[
                TypeScriptTokenV1::CompilerSyntax("export type Prior="),
                TypeScriptTokenV1::StringLiteral("π🦀"),
                TypeScriptTokenV1::CompilerSyntax(";\n"),
            ],
            origin: OriginId(0),
        }],
        &mut owner,
    )
    .unwrap();
    let prefix_length = prior.bytes.len() as u64;
    let mut output = crate::semantic::render::typescript::package::core::output::TypeDraft::empty(
        crate::semantic::target_resource::wire::closed_wire::Cleanup::new(0).unwrap(),
    );
    crate::semantic::render::typescript::package::assembly::collect::type_artifact(
        &mut output,
        ArtifactFile {
            path: actual.file.path.clone(),
            content: owner.digest(&prior.bytes).unwrap(),
            bytes: prior.bytes,
            kind: ArtifactKind::Header,
            media_type: "text/typescript".into(),
            origin_ids: vec![OriginId(0)],
        },
        Some(OriginId(0)),
        &mut owner,
    )
    .unwrap();
    let joined = adopt(actual, &mut output, &mut owner).unwrap();
    let result = output.read();
    let file = &result.rendered.files[0];
    for (binding, expected) in joined.iter().zip(expected) {
        assert!(binding.declaration_start >= prefix_length);
        assert_eq!(
            &file.bytes[binding.declaration_start as usize..binding.declaration_end as usize],
            expected.as_bytes()
        );
        assert!(
            result
                .rendered
                .origins
                .mappings
                .iter()
                .any(|mapping| mapping.artifact_content == file.content
                    && mapping.generated.start == binding.declaration_start
                    && mapping.generated.end == binding.declaration_end
                    && mapping.origins == [binding.origin])
        );
    }
    assert!(
        result
            .rendered
            .origins
            .mappings
            .iter()
            .all(|mapping| mapping.artifact_content == file.content)
    );
    assert_eq!(file.content, owner.digest(&file.bytes).unwrap());
    packet::save(&mut output, &mut owner);
}
