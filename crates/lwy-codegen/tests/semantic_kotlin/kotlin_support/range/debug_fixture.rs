use super::facts;
use crate::support;
use lwy_codegen::semantic::{
    graph::*,
    range_protocol::RangeValidationContextV1,
    render::kotlin::*,
    request::*,
    target_binding_plan::{BindingBuiltinInputV1, BuiltinSourceRef},
    target_resource::validate_range_request_v1,
    target_types::*,
    validate::ValidationIssue,
};

pub(super) fn run(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    context: &RangeValidationContextV1<'_>,
    facts: &facts::Facts,
) -> TargetTypesV1 {
    let mut request = request.clone();
    let range = request
        .graph
        .nodes
        .iter_mut()
        .find(|node| node.id == TypeId(33))
        .unwrap();
    range.derives.push(Derive {
        protocol: "Debug".into(),
        codec_profile: None,
    });
    let no_support =
        validate_range_request_v1(&request, context).expect("valid structural Debug selection");
    let error = render_kotlin_range_v1(&no_support, options).unwrap_err();
    assert!(
        error.diagnostics[0]
            .message
            .contains("approved typed DebugLimits support reference")
    );

    let public_field = |name, id| RenderedField {
        visibility: Visibility::Public,
        ..super::wire_field(name, TypeId(id))
    };
    let identity = |declaration: &RenderSymbolId| ConcreteTypeIdentity {
        declaration: declaration.clone(),
        type_arguments: vec![],
        const_arguments: vec![],
        argument_order: vec![],
    };
    request.graph.nodes.extend([
        support::node(
            60,
            TypeShape::Record {
                identity: identity(&facts.limits),
                fields: vec![public_field("max_depth", 7), public_field("max_bytes", 8)],
            },
        ),
        support::node(
            61,
            TypeShape::Enum {
                identity: identity(&facts.size_error),
                cases: vec![EnumCase {
                    name: "limit".into(),
                    wire_name: "limit".into(),
                    constructor_visibility: Visibility::Public,
                }],
            },
        ),
        support::node(
            62,
            TypeShape::Result {
                ok: TypeId(21),
                error: TypeId(61),
            },
        ),
    ]);
    request.graph.roots.extend([TypeId(60), TypeId(62)]);
    for (symbol, suffix) in [
        (&facts.limits, "debug_limits"),
        (&facts.size_error, "overflow"),
    ] {
        request.module_names.push(ModuleName {
            module: symbol.module.clone(),
            target: vec![options.package.package.public_entry.clone(), suffix.into()],
        });
    }
    let builtin = facts.builtin();
    let BuiltinSourceRef::Symbol(source) = builtin.source else {
        unreachable!()
    };
    let [required] = builtin.requirements else {
        unreachable!()
    };
    // Fixture composition joins retained std facts to Task 61's verified public APP port.
    let target = TargetSymbol {
        package: options.package.dependencies[0].clone(),
        module: ["learnwy", "app", "std", "RangeDebug"]
            .map(str::to_owned)
            .to_vec(),
        name: "formatOwned".into(),
        kind: TargetSymbolKindV1::Function,
    };
    let approval = KotlinRangeDebugPortApprovalV1 {
        profile: &options.package.profile,
        source,
        requirement: required,
        target: &target,
    };
    let support = KotlinRangeDebugSupportV1 {
        builtin,
        approval: &approval,
        limits: TypeId(60),
        result: TypeId(62),
    };
    let validated = validate_range_request_v1(&request, context)
        .expect("approved Range graph with std support");
    let result = render_kotlin_range_debug_v1(&validated, options, &support)
        .expect("exact std Debug support");
    assert_eq!(result.api.requirements.as_slice(), builtin.requirements);
    assert_eq!(
        result.rendered.helper_requirements.as_slice(),
        builtin.requirements
    );
    let mut wrong_revision = required.clone();
    wrong_revision.revision.patch += 1;
    let mut wrong_identity = required.clone();
    wrong_identity.contract_id.push_str(".foreign");
    for requirements in [&[][..], &[wrong_revision][..], &[wrong_identity][..]] {
        let candidate = KotlinRangeDebugSupportV1 {
            builtin: BindingBuiltinInputV1 {
                requirements,
                ..builtin
            },
            ..support
        };
        let rejected = render_kotlin_range_debug_v1(&validated, options, &candidate).unwrap_err();
        assert_eq!(rejected.issue, ValidationIssue::Helper);
        assert!(
            rejected.diagnostics[0]
                .message
                .contains("independent profile approval")
        );
    }
    let op = result
        .api
        .operations
        .iter()
        .find(|op| op.role == ValueOperationRoleV1::Debug)
        .unwrap();
    assert_eq!(op.type_id, TypeId(33));
    assert_eq!(op.signature.context, TargetContextV1::Call);
    assert_eq!(
        op.signature
            .parameters
            .iter()
            .map(|p| (&p.r#type, p.ownership))
            .collect::<Vec<_>>(),
        [
            (&TargetTypeRefV1::Graph(TypeId(33)), Ownership::Value),
            (&TargetTypeRefV1::Graph(TypeId(60)), Ownership::Value)
        ]
    );
    assert_eq!(op.signature.returns, TargetTypeRefV1::Graph(TypeId(62)));
    assert_eq!(op.signature.return_ownership, ReturnOwnership::Owned);

    let mut wrong = request;
    let TypeShape::Record { fields, .. } = &mut wrong
        .graph
        .nodes
        .iter_mut()
        .find(|node| node.id == TypeId(60))
        .unwrap()
        .shape
    else {
        unreachable!()
    };
    fields.swap(0, 1);
    let validated =
        validate_range_request_v1(&wrong, context).expect("structurally valid wrong limits order");
    let rejected = render_kotlin_range_debug_v1(&validated, options, &support).unwrap_err();
    assert!(
        rejected.diagnostics[0]
            .message
            .contains("differs from the approved FMT/debug")
    );
    result
}
