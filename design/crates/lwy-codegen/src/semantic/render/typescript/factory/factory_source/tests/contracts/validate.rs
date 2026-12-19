//! Actual Tuple RootBindings.validate has one borrowed receiver and a Boolean result.
use super::*;
use crate::semantic::render::typescript::factory::factory_source::checks::member_signature;

enum Shape {
    Tuple,
    Outcome,
}

fn with_validate(
    shape: Shape,
    run: impl FnOnce(&FactoryInput<'_, '_>, TypeOperationV1, &mut SourceTargetWorkV1<'_, '_>),
) {
    fixture(|input, owner| {
        let children = [TypeId(1)];
        let source = TypeIr {
            id: TypeId(2),
            origin: OriginId(2),
            storage: StorageIr::Root(match shape {
                Shape::Tuple => RootPayload::Tuple(&children),
                Shape::Outcome => RootPayload::Sum(SumStorage::Outcome {
                    value: TypeId(1),
                    error: TypeId(1),
                }),
            }),
        };
        let old = input.families.types;
        let types = [
            NativeType {
                source: old[0].source,
                name: old[0].name,
                binding: old[0].binding,
                wrapper: old[0].wrapper,
            },
            NativeType {
                source: &source,
                name: old[1].name,
                binding: old[1].binding,
                wrapper: old[1].wrapper,
            },
        ];
        let families = FamilyInput {
            support: &[],
            types: &types,
            namespaces: NativeNamespaces {
                runtime: input.families.namespaces.runtime,
                values: input.families.namespaces.values,
                standard: input.families.namespaces.standard,
            },
            representations_name: input.families.representations_name,
        };
        let FactoryEntryBasis::TypeOperation(template) = input.entries[0].basis else {
            panic!("operation fixture");
        };
        let operation = TypeOperationV1 {
            role: ValueOperationRoleV1::Validate,
            signature: ConcreteTargetSignatureV1 {
                context: TargetContextV1::Call,
                convention: TargetConventionV1::Leaf,
                parameters: vec![TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(2)),
                    ownership: Ownership::Borrow,
                }],
                returns: TargetTypeRefV1::Graph(TypeId(1)),
                return_ownership: ReturnOwnership::Value,
            },
            ownership: vec![Ownership::Borrow],
            ..template.clone()
        };
        run(
            &FactoryInput {
                families: &families,
                ..*input
            },
            operation,
            owner,
        );
    });
}

#[test]
fn tuple_validate_keeps_the_actual_root_boolean_signature() {
    with_validate(Shape::Tuple, |input, operation, owner| {
        member_signature::check(input, TypeId(2), FamilyMember::Validate, &operation, owner)
            .unwrap();
    });
}

#[test]
fn tuple_validate_rejects_consistent_wrong_receiver_result_arity_or_ownership() {
    for mutate in [
        (|operation: &mut TypeOperationV1| {
            operation.signature.parameters.clear();
            operation.ownership.clear();
        }) as fn(&mut TypeOperationV1),
        |operation| {
            operation
                .signature
                .parameters
                .push(operation.signature.parameters[0].clone());
            operation.ownership.push(Ownership::Borrow);
        },
        |operation| {
            operation.signature.parameters[0].r#type = TargetTypeRefV1::Graph(TypeId(1));
        },
        |operation| {
            operation.signature.returns = TargetTypeRefV1::Graph(TypeId(2));
        },
        |operation| {
            operation.signature.parameters[0].ownership = Ownership::Own;
            operation.ownership[0] = Ownership::Own;
        },
        |operation| {
            operation.signature.parameters[0].ownership = Ownership::Value;
            operation.ownership[0] = Ownership::Value;
        },
    ] {
        with_validate(Shape::Tuple, |input, mut operation, owner| {
            mutate(&mut operation);
            assert!(matches!(
                member_signature::check(
                    input,
                    TypeId(2),
                    FamilyMember::Validate,
                    &operation,
                    owner
                ),
                Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
                    code: RenderRejectCode::ContractMismatch,
                    ..
                }))
            ));
        });
    }
}

#[test]
fn nominal_outcome_has_no_root_validate_port() {
    with_validate(Shape::Outcome, |input, operation, owner| {
        assert!(!supports_validation(
            &input.families.types[1].source.storage
        ));
        assert!(
            member_signature::check(input, TypeId(2), FamilyMember::Validate, &operation, owner)
                .is_err()
        );
    });
}
