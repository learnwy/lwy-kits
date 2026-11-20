//! Equal child types cannot make two constant-index tuple projections interchangeable.
use super::super::super::{native_types::*, representation::*};
use super::*;
use crate::semantic::render::typescript::support::test_support::*;
use crate::semantic::{
    graph::*, render_control::*, symbol::EmittedSymbol, target_resource::SourceTargetWorkV1,
    target_types::*,
};

#[test]
fn tuple_port_requires_the_exact_finite_member_even_for_equal_child_types() {
    for selected in [FamilyMember::Field(0), FamilyMember::Field(1)] {
        let request = super::super::super::text::tests::request();
        let control = SourceRenderControlV1 {
            probe: &Continue,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        let children = [TypeId(1), TypeId(1)];
        let source = TypeIr {
            id: TypeId(2),
            origin: OriginId(1),
            storage: StorageIr::Root(RootPayload::Tuple(&children)),
        };
        let types = [NativeType {
            source: &source,
            name: "Pair",
            binding: "pairBinding",
            wrapper: "Pair",
        }];
        let input = FamilyInput {
            support: &[],
            types: &types,
            namespaces: NativeNamespaces {
                runtime: "Runtime",
                values: "Values",
                standard: "Standard",
            },
            representations_name: "Representations",
        };
        let operation = TypeOperationV1 {
            type_id: TypeId(2),
            role: ValueOperationRoleV1::Project,
            member: Some("item0".into()),
            target: EmittedSymbol {
                module: vec!["types".into()],
                name: "getFirst".into(),
                artifact: "types.ts".into(),
            },
            signature: ConcreteTargetSignatureV1 {
                context: TargetContextV1::Call,
                parameters: vec![TargetParameterV1 {
                    r#type: TargetTypeRefV1::Graph(TypeId(2)),
                    ownership: Ownership::Borrow,
                }],
                returns: TargetTypeRefV1::Graph(TypeId(1)),
                return_ownership: ReturnOwnership::Value,
                convention: TargetConventionV1::Leaf,
            },
            visibility: TargetVisibilityV1::Public,
            ownership: vec![Ownership::Borrow],
            return_ownership: ReturnOwnership::Value,
        };
        let actual = check_operation(&input, TypeId(2), selected, &operation, &mut owner);
        if matches!(selected, FamilyMember::Field(0)) {
            actual.unwrap();
        } else {
            assert!(matches!(actual, Err(SourceTypeRenderErrorV1::Rejected(_))));
        }
    }
}
