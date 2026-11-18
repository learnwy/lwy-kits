//! H contracts select real public ports; they never assert Source qualification.
use super::*;
pub(super) fn selection(
    id: &str,
    owner: &str,
    member: &str,
    declaration: &DeclSignature,
    runtime: &NativePackageRef,
    contracts: &mut Vec<HelperContract>,
) -> TargetHelperBindingV1 {
    let contract = revision(id);
    contracts.push(HelperContract {
        id: id.into(),
        revision: contract.clone(),
        public_entry: runtime.public_entry.clone(),
        symbols: vec![HelperSymbol {
            id: id.into(),
            signature: declaration.clone(),
            abi: None,
        }],
        algorithm_revision: contract.clone(),
        data_revisions: vec![],
        catalogue_leaves: vec!["synthetic/sum".into()],
        transitive: vec![],
    });
    TargetHelperBindingV1 {
        requirement: HelperRequirement {
            contract_id: id.into(),
            revision: contract.clone(),
            symbols: vec![id.into()],
        },
        symbol_id: id.into(),
        declaration: declaration.clone(),
        target: TargetSymbol {
            package: runtime.clone(),
            module: vec![owner.into()],
            name: member.into(),
            kind: TargetSymbolKindV1::Function,
        },
        abi: BoundaryAbi::LanguageModule {
            contract: contract.clone(),
        },
        convention: TargetConventionV1::Leaf,
        contract,
    }
}
