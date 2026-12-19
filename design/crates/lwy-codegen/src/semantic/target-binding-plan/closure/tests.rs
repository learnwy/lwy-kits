//! Contract IDs and complete revision identities are joined independently.
use super::*;
use crate::semantic::graph::{Digest, ReturnOwnership, Revision};

fn helper(id: &str, component: &str, symbol: &str) -> HelperContract {
    let revision = Revision {
        component: component.into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("a".repeat(64)),
    };
    HelperContract {
        id: id.into(),
        revision: revision.clone(),
        public_entry: "helpers".into(),
        symbols: vec![HelperSymbol {
            id: symbol.into(),
            signature: DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Tuple(vec![]),
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            },
            abi: None,
        }],
        algorithm_revision: revision,
        data_revisions: vec![],
        catalogue_leaves: vec!["test/run".into()],
        transitive: vec![],
    }
}
fn needed(contract: &HelperContract, symbol: &str) -> HelperRequirement {
    HelperRequirement {
        contract_id: contract.id.clone(),
        revision: contract.revision.clone(),
        symbols: vec![symbol.into()],
    }
}
fn with_k<T>(run: impl for<'w, 'p> FnOnce(&mut Kernel<'w, 'p>) -> Result<T, E>) -> Result<T, E> {
    crate::semantic::target_resource::with_independent_kernel(
        &RenderLimits {
            steps: 1_000_000,
            artifact_bytes: 1_000_000,
            type_nodes: 1000,
            artifact_files: 10,
        },
        run,
    )
}
fn selected(requirement: &HelperRequirement, contracts: &[HelperContract]) -> Result<(), E> {
    with_k(|k| {
        let (_, contract) = super::requirement(requirement, contracts, k)?;
        assert_eq!(contract.id, requirement.contract_id);
        assert_eq!(contract.revision, requirement.revision);
        Ok(())
    })
}
fn checked_closure(
    requirements: &[HelperRequirement],
    roots: &[HelperRequirement],
    contracts: &[HelperContract],
) -> Result<Vec<usize>, E> {
    with_k(|k| super::complete(requirements, roots, contracts, k))
}

#[test]
fn helper_contract_identity_is_independent_of_revision_component() {
    let same = helper("same", "same", "run");
    let requirement = needed(&same, "run");
    assert_eq!(selected(&requirement, &[same]), Ok(()));
    // Original metadata uses these separate IDs. This unit fixture carries no
    // Source authority or target implementation; only the helper join is exercised.
    let distinct = helper("H-NUM", "h-num-declarations", "run");
    let requirement = needed(&distinct, "run");
    assert_eq!(selected(&requirement, &[distinct]), Ok(()));
}

#[test]
fn helper_requirement_keeps_exact_revision_unique_id_and_symbol_checks() {
    let contract = helper("H-NUM", "h-num-declarations", "run");
    let requirement = needed(&contract, "run");
    let contracts = [contract];
    assert_eq!(selected(&requirement, &contracts), Ok(()));
    let mut revisions = vec![requirement.revision.clone(); 5];
    revisions[0].component.push_str("-other");
    revisions[1].major += 1;
    revisions[2].minor += 1;
    revisions[3].patch += 1;
    revisions[4].content = Digest("b".repeat(64));
    for revision in revisions {
        let mut changed = requirement.clone();
        changed.revision = revision;
        assert!(matches!(
            selected(&changed, &contracts),
            Err(E::Resource(R::HelperMismatch))
        ));
    }
    let mut missing = requirement.clone();
    missing.contract_id = "missing".into();
    assert!(matches!(
        selected(&missing, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
    let duplicate = [contracts[0].clone(), contracts[0].clone()];
    assert!(matches!(
        selected(&requirement, &duplicate),
        Err(E::Resource(R::DuplicateKey))
    ));
    let mut empty = requirement.clone();
    empty.symbols.clear();
    assert!(matches!(
        selected(&empty, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
    let mut unknown = requirement.clone();
    unknown.symbols = vec!["unknown".into()];
    assert!(matches!(
        selected(&unknown, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
}

#[test]
fn helper_closure_keeps_exact_transitive_coverage_and_cycle_rejection() {
    let mut root = helper("A", "a-declarations", "run");
    let mut dependency = helper("B", "b-declarations", "read");
    let mut unused = dependency.symbols[0].clone();
    unused.id = "unused".into();
    dependency.symbols.push(unused);
    let root_needed = needed(&root, "run");
    let dependency_needed = needed(&dependency, "read");
    root.transitive.push(dependency_needed.clone());
    let contracts = [root, dependency];
    let requirements = [root_needed.clone(), dependency_needed];
    let roots = [root_needed];
    let used = checked_closure(&requirements, &roots, &contracts).unwrap();
    let ids: std::collections::BTreeSet<_> =
        used.iter().map(|index| &contracts[*index].id).collect();
    let carried: std::collections::BTreeSet<_> =
        requirements.iter().map(|r| &r.contract_id).collect();
    assert_eq!(ids, carried);
    assert!(matches!(
        checked_closure(&requirements[..1], &roots, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
    let mut cycle = contracts.clone();
    cycle[1].transitive.push(roots[0].clone());
    assert!(matches!(
        checked_closure(&requirements, &roots, &cycle),
        Err(E::Resource(R::HelperMismatch))
    ));
    let mut extra = requirements.clone();
    // This is an offered symbol, so only the exact closure-coverage rule rejects it.
    extra[1].symbols.push("unused".into());
    assert!(matches!(
        checked_closure(&extra, &roots, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
    let mut stale_carried = requirements.clone();
    stale_carried[1].revision.patch += 1;
    assert!(matches!(
        checked_closure(&stale_carried, &roots, &contracts),
        Err(E::Resource(R::HelperMismatch))
    ));
}
