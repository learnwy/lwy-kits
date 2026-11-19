//! Validated key caches preserve permitted permutations and original error order.
use super::super::*;
use super::leaf_set;
fn with_k<T>(
    steps: u64,
    bytes: u64,
    run: impl for<'w, 'p> FnOnce(&mut Kernel<'w, 'p>) -> Result<T, E>,
) -> Result<T, E> {
    crate::semantic::target_resource::with_independent_kernel(
        &RenderLimits {
            steps,
            artifact_bytes: bytes,
            type_nodes: 1000,
            artifact_files: 10,
        },
        run,
    )
}
fn rows() -> Vec<HelperContract> {
    ["a", "\n", "\"", "漢"]
        .into_iter()
        .map(|id| HelperContract {
            id: id.into(),
            revision: revision(),
            public_entry: "entry".into(),
            symbols: vec![],
            algorithm_revision: revision(),
            data_revisions: vec![],
            catalogue_leaves: vec![],
            transitive: vec![],
        })
        .collect()
}
fn revision() -> Revision {
    Revision {
        component: "fixture".into(),
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest("0".repeat(64)),
    }
}
fn check(a: &[HelperContract], b: &[HelperContract]) -> Result<(), E> {
    with_k(10_000_000, 10_000_000, |k| keyed_equal(a, b, |r| &r.id, k))
}
#[test]
fn validated_matching_preserves_permutations_complete_values_and_duplicate_missing_errors() {
    let a = rows();
    let mut b = rows();
    b.reverse();
    assert!(check(&a, &b).is_ok());
    b.rotate_left(1);
    assert!(check(&a, &b).is_ok());
    b[0].public_entry = "different".into();
    assert!(matches!(check(&a, &b), Err(E::IndexMismatch)));
    let mut b = rows();
    b[1].id = b[0].id.clone();
    assert!(matches!(check(&a, &b), Err(E::Resource(R::DuplicateKey))));
    let mut b = rows();
    b[0].id = "missing".into();
    assert!(matches!(check(&a, &b), Err(E::IndexMismatch)));
    let mut b = rows();
    b[0].public_entry = "mismatch-first".into();
    b[1].data_revisions.push(Revision {
        content: Digest("invalid".into()),
        ..revision()
    });
    assert!(matches!(check(&a, &b), Err(E::IndexMismatch)));
    let mut b = rows();
    b[3].data_revisions.push(Revision {
        content: Digest("invalid".into()),
        ..revision()
    });
    assert!(matches!(check(&a, &b), Err(E::Resource(R::Encoding))));
    let mut a = rows();
    for row in &mut a {
        row.symbols.push(HelperSymbol {
            id: "late".into(),
            signature: DeclSignature {
                type_parameters: vec![],
                const_parameters: vec![],
                codec_profile_parameters: vec![],
                parameters: vec![],
                returns: DeclType::Tuple(vec![DeclType::SelfType]),
                return_ownership: ReturnOwnership::Value,
                call_mode: DeclCallMode::Sync,
                effects: vec![],
            },
            abi: None,
        });
    }
    let mut b = a.clone();
    b[3].symbols[0].signature.returns = DeclType::Parameter(7);
    assert!(matches!(check(&a, &b), Err(E::IndexMismatch)));
    assert!(matches!(
        with_k(0, 1, |k| keyed_equal(&a, &b[..3], |r| &r.id, k)),
        Err(E::IndexMismatch)
    ));
    a[1].id = a[0].id.clone();
    b[3].data_revisions.push(Revision {
        content: Digest("invalid".into()),
        ..revision()
    });
    assert!(matches!(check(&a, &b), Err(E::Resource(R::DuplicateKey))));
}
#[test]
fn validated_matching_caches_full_canonical_keys_and_keeps_byte_controls() {
    let values = vec!["\n".to_string(), "a".into(), "\"".into(), "漢".into()];
    with_k(1_000_000, 1_000_000, |mut k| {
        let cache = k.ordered_keys(&values, |s| s).unwrap();
        let mut expected: Vec<_> = values
            .iter()
            .enumerate()
            .map(|(i, s)| (k.key(s).unwrap(), i))
            .collect();
        expected.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            k.order(&values, |s| s).unwrap(),
            expected.iter().map(|p| p.1).collect::<Vec<_>>()
        );
        for value in &values {
            let key = k.key(value).unwrap();
            assert_eq!(cache.find(&key, &mut k).unwrap(), Some(value));
        }
        assert!(
            cache
                .find(&k.key(&"absent".to_string()).unwrap(), &mut k)
                .unwrap()
                .is_none()
        );
        k.limit_bytes(1);
        assert!(matches!(k.ordered_keys(&values, |s| s), Err(R::Limit)));
        Ok(())
    })
    .unwrap();
}
#[test]
fn validated_matching_fits_budget_that_repeated_linear_matching_exhausts() {
    let a: Vec<_> = (0..128)
        .map(|i| format!("long-common-contract-identity-{i:04}"))
        .collect();
    let mut b = a.clone();
    b.reverse();
    assert!(with_k(500_000, 1_000_000, |k| keyed_equal(&a, &b, |v| v, k)).is_ok());
    let old = with_k(500_000, 1_000_000, |k| {
        k.order(&a, |v| v)?;
        k.order(&b, |v| v)?;
        for value in &a {
            k.unit()?;
            let found = k.find(&b, value, |v| v)?.ok_or(E::IndexMismatch)?;
            if !k.equal(value, found)? {
                return Err(E::IndexMismatch);
            }
        }
        Ok(())
    });
    assert!(matches!(old, Err(E::Resource(R::Limit))));
}
#[test]
fn validated_matching_leaf_membership_preserves_permutations_and_does_not_validate_raw_find() {
    let values = rows();
    let index: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(n, r)| LeafDispositionV1 {
            leaf: r.id.clone(),
            source: BuiltinSourceRef::Syntax {
                production: "fixture".into(),
            },
            semantics: revision(),
            disposition: LeafDispositionKindV1::IdentityOnly(IdentityReasonV1::Syntax),
            requirements: vec![],
            origin: OriginId(n as u64),
        })
        .collect();
    let mut leaves: Vec<_> = values.iter().map(|r| r.id.clone()).collect();
    leaves.reverse();
    with_k(1_000_000, 1_000_000, |mut k| {
        assert!(leaf_set(&index, &leaves, &mut k).is_ok());
        let mut bad = leaves.clone();
        bad[0] = "absent".into();
        assert!(matches!(
            leaf_set(&index, &bad, &mut k),
            Err(E::IndexMismatch)
        ));
        bad = leaves.clone();
        bad[1] = bad[0].clone();
        assert!(matches!(
            leaf_set(&index, &bad, &mut k),
            Err(E::Resource(R::DuplicateKey))
        ));
        assert!(matches!(
            leaf_set(&index, &leaves[..3], &mut k),
            Err(E::IndexMismatch)
        ));
        let raw = vec!["x".to_string(), "x".to_string()];
        assert_eq!(
            k.find(&raw, &"x".to_string(), |v| v).unwrap(),
            Some(&raw[0])
        );
        Ok(())
    })
    .unwrap();
}
