//! Explicit synthetic producer metadata, never an emitted role or Source capability.
use super::*;

pub(super) fn plan(
    request: &TypeEmissionRequest,
    package: &TargetPackagePlanV1,
    binding: &TargetRequestBindingV1,
    function: &RenderSymbolId,
    signature: &DeclSignature,
    location: &Vec<String>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> (TargetBindingPlanV1, LeafDispositionV1, ConcreteBindingKeyV1) {
    let mut key = ConcreteBindingKeyV1 {
        operation: OperationIdentityV1::Declaration(function.clone()),
        arguments: vec![],
        signature: signature.clone(),
        finite_call: FiniteCallV1::Ordinary,
    };
    key.signature.parameters[0].name = "p0".into();
    let target = allocate_target_binding_symbols_with_work_v1(
        request,
        "fixture/identity",
        &key,
        TargetConventionV1::Leaf,
        &BindingSymbolLocationV1 {
            package: &package.package,
            module: location,
            kind: TargetSymbolKindV1::Function,
            token_limit: package.symbol_limit,
            qualified_limit: 100_000,
        },
        package,
        &[],
        &[OriginId(1)],
        owner,
    )
    .unwrap()
    .primary;
    let helper = &request.helper_contracts[0];
    let requirement = HelperRequirement {
        contract_id: helper.id.clone(),
        revision: helper.revision.clone(),
        symbols: vec!["operation".into()],
    };
    let contract = revision("lwy.app.target-binding");
    let selection = TargetHelperBindingV1 {
        requirement: requirement.clone(),
        symbol_id: "operation".into(),
        declaration: signature.clone(),
        target: target.clone(),
        abi: BoundaryAbi::LanguageModule {
            contract: contract.clone(),
        },
        convention: TargetConventionV1::Leaf,
        contract: contract.clone(),
    };
    let row = LeafDispositionV1 {
        leaf: "fixture/identity".into(),
        source: BuiltinSourceRef::Symbol(function.clone()),
        semantics: request.graph.semantics.clone(),
        disposition: LeafDispositionKindV1::CallableTemplate {
            declaration: function.clone(),
            signature: signature.clone(),
        },
        requirements: vec![requirement.clone()],
        origin: OriginId(1),
    };
    let candidate = TargetBindingPlanV1 {
        schema: "lwy.target-binding-plan".into(),
        major: 1,
        minor: 0,
        contract,
        binding: binding.clone(),
        library: function.module.package.clone(),
        bundle_content: Digest("5".repeat(64)),
        index: vec![row.clone()],
        instances: vec![BindingInstanceV1 {
            leaf: row.leaf.clone(),
            key: key.clone(),
            signature_basis: SignatureBasisV1::DeclarationSignature(signature.clone()),
            normalized_signature: signature.clone(),
            visibility: TargetVisibilityV1::Public,
            convention: TargetConventionV1::Leaf,
            selection: selection.clone(),
            roles: vec![BindingRoleV1 {
                role: BindingRoleKindV1::Call,
                target,
                abi: selection.abi.clone(),
                signature: BindingEntrySignatureV1 {
                    context: BindingEntryContextV1::Call,
                    parameters: vec![BindingParameterV1::Source {
                        r#type: TargetTypeRefV1::Graph(TypeId(17)),
                        ownership: Ownership::Value,
                    }],
                    returns: BindingReturnV1::Call {
                        result: TargetTypeRefV1::Graph(TypeId(17)),
                        ownership: ReturnOwnership::Value,
                    },
                },
            }],
            control: None,
            requirements: vec![requirement],
            origins: vec![OriginId(1)],
        }],
    };
    (candidate, row, key)
}
