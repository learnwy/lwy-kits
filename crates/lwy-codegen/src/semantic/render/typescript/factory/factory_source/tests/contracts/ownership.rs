//! Clone cannot consume its input or acquire affine ownership in both adapter tables.
use super::*;

#[test]
fn ordinary_clone_keeps_borrowed_input_and_value_result_ownership() {
    for mutation in 0..3 {
        fixture(|input, owner| {
            let FactoryEntryBasis::TypeOperation(original) = input.entries[0].basis else {
                panic!("type operation");
            };
            let mut operation = original.clone();
            operation.role = ValueOperationRoleV1::Clone;
            operation.signature.parameters[0].r#type = TargetTypeRefV1::Graph(TypeId(2));
            // Positive control reaches the original family signature validator.
            crate::semantic::render::typescript::factory::factory_source::checks::member_signature::check(
                input,
                TypeId(2),
                FamilyMember::Clone,
                &operation,
                owner,
            )
            .unwrap();
            match mutation {
                0 => operation.signature.parameters[0].ownership = Ownership::Own,
                1 => operation.signature.parameters[0].ownership = Ownership::Value,
                _ => operation.signature.return_ownership = ReturnOwnership::Owned,
            }
            operation.ownership = operation
                .signature
                .parameters
                .iter()
                .map(|parameter| parameter.ownership)
                .collect();
            operation.return_ownership = operation.signature.return_ownership;
            let adapter = GeneratedBodyAdapterInputV1 {
                signature: GeneratedBodySignatureV1::TypeOperation(&operation.signature),
                ..input.entries[0].adapters.direct().unwrap().wrapper
            };
            let helpers = [adapter];
            let entries = [LeafFactoryEntry {
                basis: FactoryEntryBasis::TypeOperation(&operation),
                port: LeafPort::Family {
                    ty: TypeId(2),
                    member: FamilyMember::Clone,
                },
                adapters: EmittedPorts::Direct {
                    wrapper: adapter,
                    helpers: &helpers,
                },
                ..input.entries[0]
            }];
            assert!(matches!(
                emit(
                    &FactoryInput {
                        entries: &entries,
                        ..*input
                    },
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
