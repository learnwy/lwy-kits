use super::*;
use crate::semantic::{
    request::{OriginTransform, RenderLimits},
    target_resource::with_independent_kernel,
};

fn table(ids: &[u64]) -> OriginTable {
    OriginTable {
        schema: "lwy.origins".into(),
        major: 1,
        minor: 0,
        snapshot: crate::semantic::graph::Digest("0".repeat(64)),
        entries: ids
            .iter()
            .map(|id| OriginEntry {
                id: OriginId(*id),
                source: None,
                parents: vec![],
                transform: OriginTransform::Synthetic,
                symbol: None,
                instance: None,
                helper: None,
            })
            .collect(),
        mappings: vec![],
    }
}
fn limits(bytes: u64, steps: u64) -> RenderLimits {
    RenderLimits {
        type_nodes: 1000,
        artifact_files: 1,
        artifact_bytes: bytes,
        steps,
    }
}
#[test]
fn checked_origin_lookup_empty_table_keeps_no_key_validation() {
    let table = table(&[]);
    let origins = Origins::new(&table);
    with_independent_kernel(&limits(0, 1), |k| {
        let before = k.performed();
        assert_eq!(origins.find(OriginId(u64::MAX), k)?, None);
        assert_eq!(k.performed(), before);
        Ok::<_, E>(())
    })
    .unwrap();
}
#[test]
fn checked_origin_lookup_matches_full_wire_and_original_first_match() {
    let table = table(&[u64::MAX, 10, 2, 0, 10]);
    let origins = Origins::new(&table);
    with_independent_kernel(&limits(22, 1_000_000), |k| {
        for left in &table.entries {
            for right in &table.entries {
                assert_eq!(k.equal(&left.id, &right.id)?, left.id == right.id);
            }
        }
        for query in [0, 2, 10, 999, u64::MAX] {
            let old = k.find(&table.entries, &OriginId(query), |e| &e.id)?;
            let new = origins.find(OriginId(query), k)?;
            assert_eq!(old.map(|v| v as *const _), new.map(|v| v as *const _));
        }
        Ok::<_, E>(())
    })
    .unwrap();
}
#[test]
fn checked_origin_lookup_retains_small_byte_bound_and_warm_fallback() {
    let table = table(&[0, u64::MAX, 3]);
    for bytes in 0..=22 {
        let origins = Origins::new(&table);
        with_independent_kernel(&limits(bytes, 1_000_000), |k| {
            let old = k
                .find(&table.entries, &OriginId(3), |e| &e.id)
                .map(|v| v.map(|v| v as *const _));
            let new = origins
                .find(OriginId(3), k)
                .map(|v| v.map(|v| v as *const _));
            assert_eq!(old, new);
            Ok::<_, E>(())
        })
        .unwrap();
    }
    let origins = Origins::new(&table);
    with_independent_kernel(&limits(22, 1_000_000), |k| {
        assert!(origins.find(OriginId(3), k)?.is_some());
        k.limit_bytes(3);
        assert_eq!(origins.find(OriginId(3), k), Err(E::Limit));
        Ok::<_, E>(())
    })
    .unwrap();
}
#[test]
fn checked_origin_lookup_does_not_cache_failed_build_or_bypass_warm_work() {
    let table = table(&[9, 1, 4]);
    let origins = Origins::new(&table);
    assert_eq!(
        with_independent_kernel(&limits(22, 1), |k| origins.find(OriginId(9), k)),
        Err(E::Limit)
    );
    assert!(origins.order.get().is_none());
    with_independent_kernel(&limits(22, 1_000_000), |k| {
        assert!(origins.find(OriginId(9), k)?.is_some());
        Ok::<_, E>(())
    })
    .unwrap();
    assert_eq!(
        with_independent_kernel(&limits(22, 1), |k| origins.find(OriginId(9), k)),
        Err(E::Limit)
    );
}
