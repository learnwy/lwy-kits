use super::super::super::preparation::preparation_test_support as fixture;
use super::*;
use crate::semantic::render_control::*;
use std::cell::Cell;
struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
fn rows() -> Vec<DeclarationBindingV1> {
    let original = fixture::symbol("same", DeclarationKind::Function);
    let mut other_package = original.clone();
    other_package.module.package.source = fixture::digest(b"other instance");
    let mut other_path = original.clone();
    other_path.declaration_path.push("inner".into());
    [other_path, original, other_package]
        .into_iter()
        .enumerate()
        .map(|(i, symbol)| DeclarationBindingV1 {
            symbol,
            origin: OriginId(i as u64 + 1),
            body: DeclarationBodyV1::IdentityOnly,
        })
        .collect()
}
#[test]
fn task78_canonical_lookup_preserves_full_identity_and_missing_reference() {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let mut rows = rows();
    k.sort(&mut rows, |row| &row.symbol).unwrap();
    k.canonical(&rows, |row| &row.symbol).unwrap();
    let canonical = CanonicalIndex::new(&rows, &mut k).unwrap();
    let table = canonical.view();
    for row in &rows {
        assert!(std::ptr::eq(table.find(&row.symbol, &mut k).unwrap(), row));
    }
    let mut missing = rows[0].symbol.clone();
    missing.kind = DeclarationKind::Constant;
    assert!(matches!(
        table.find(&missing, &mut k),
        Err(E::MissingReference)
    ));
}
#[test]
fn task78_canonical_lookup_requires_original_order_admission() {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let mut rows = rows();
    k.sort(&mut rows, |row| &row.symbol).unwrap();
    rows.reverse();
    assert!(matches!(validate_bodies(&rows, &mut k), Err(E::Encoding)));
}
#[test]
fn task78_canonical_lookup_retains_limit_and_first_control() {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let mut rows = rows();
    {
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        let mut k = Kernel {
            work: &mut work,
            bytes: 1_000_000,
        };
        k.sort(&mut rows, |row| &row.symbol).unwrap();
        k.canonical(&rows, |row| &row.symbol).unwrap();
        let canonical = CanonicalIndex::new(&rows, &mut k).unwrap();
        k.tighten_steps(k.performed() + 1).unwrap();
        assert!(matches!(
            canonical.view().find(&rows[0].symbol, &mut k),
            Err(E::Limit)
        ));
    }
    let mut work = RenderWorkV1::new(
        SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        },
        1_000_000,
    )
    .unwrap();
    let canonical = CanonicalIndex::new(
        &rows,
        &mut Kernel {
            work: &mut work,
            bytes: 1_000_000,
        },
    )
    .unwrap();
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        canonical.view().find(
            &rows[0].symbol,
            &mut Kernel {
                work: &mut work,
                bytes: 1_000_000
            }
        ),
        Err(E::Limit)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        work.poll(),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
