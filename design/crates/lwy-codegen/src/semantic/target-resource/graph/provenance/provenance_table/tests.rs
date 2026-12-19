use super::super::super::super::{
    SourceTargetWorkV1, preparation::preparation_test_support as fixture,
};
use super::*;
use crate::semantic::{
    graph::*,
    render_control::*,
    request::*,
    validate::{RenderRejectCode, RenderRejected},
};
use std::cell::Cell;

struct Probe(Cell<RenderControlStateV1>);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0.get()
    }
}
// Synthetic H metadata only. No CheckedUnit, source issuer or runtime body.
fn request(entries: usize, files: usize) -> TypeEmissionRequest {
    let mut request = fixture::request();
    let sample = request.origins.entries[0].clone();
    request.origins.entries = (0..entries)
        .map(|at| {
            let mut entry = sample.clone();
            entry.id = OriginId(at as u64 + 1);
            let source = entry.source.as_mut().unwrap();
            source.file.path = format!("f{}.lwy", at % files);
            source.range = ByteRange {
                start: at as u64,
                end: at as u64 + 1,
            };
            entry
        })
        .collect();
    request.limits.steps = 30_000_000;
    request
}
fn phases(request: &TypeEmissionRequest) -> (u64, u64, u64) {
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 64,
    };
    let mut owner = SourceTargetWorkV1::new(request, &control, None).unwrap();
    owner
        .with_wire(
            request,
            |k| {
                let begin = k.performed();
                super::super::provenance::range_request_bounds(request, k)?;
                let bounds = k.performed() - begin;
                let begin = k.performed();
                table(&request.origins, k)?;
                let table_work = k.performed() - begin;
                let begin = k.performed();
                super::super::provenance::request(request, k)?;
                Ok::<_, E>((bounds, table_work, k.performed() - begin))
            },
            super::super::super::super::assembly::admission::source::mapped,
        )
        .unwrap()
}
#[test]
fn task78_provenance_revision_checks_scale_by_source_entries_and_file_groups() {
    let small = phases(&request(32, 4));
    let large = phases(&request(64, 4));
    eprintln!(
        "TARGET_PHASE H entries=32 files=4 bounds={} table={} request_provenance={}",
        small.0, small.1, small.2
    );
    eprintln!(
        "TARGET_PHASE H entries=64 files=4 bounds={} table={} request_provenance={}",
        large.0, large.1, large.2
    );
    // Fixed-size identities and a fixed file set should not require all pairs
    // of ranges: doubling the origin entries stays below quadratic growth.
    assert!(
        large.1 < small.1 * 3,
        "origin revision consistency repeats full file/revision encodings for origin pairs"
    );
}
#[test]
fn task78_provenance_revision_identity_and_conflict_are_exact() {
    let mut request = request(3, 1);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    request.origins.entries[2]
        .source
        .as_mut()
        .unwrap()
        .revision
        .host_sequence += 1;
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        owner.with_wire(
            &request,
            |k| table(&request.origins, k),
            super::super::super::super::assembly::admission::source::mapped
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::GraphInvalid,
            ..
        }))
    ));
    let mut reversed = self::request(32, 8);
    reversed.origins.entries.reverse();
    assert!(phases(&reversed).1 > 0);
    // Equal paths in distinct package instances are distinct source files.
    request.origins.entries[2]
        .source
        .as_mut()
        .unwrap()
        .file
        .package
        .source = fixture::digest(b"other package instance");
    assert!(phases(&request).1 > 0);
    request.origins.entries[2]
        .source
        .as_mut()
        .unwrap()
        .file
        .package
        .source = request.origins.entries[0]
        .source
        .as_ref()
        .unwrap()
        .file
        .package
        .source
        .clone();
    request.origins.entries[2]
        .source
        .as_mut()
        .unwrap()
        .revision
        .host_sequence = request.origins.entries[0]
        .source
        .as_ref()
        .unwrap()
        .revision
        .host_sequence;
    request.origins.entries[2]
        .source
        .as_mut()
        .unwrap()
        .revision
        .editor_version = Some(7);
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    assert!(matches!(
        owner.with_wire(
            &request,
            |k| table(&request.origins, k),
            super::super::super::super::assembly::admission::source::mapped
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::GraphInvalid,
            ..
        }))
    ));
}
#[test]
fn task78_provenance_revision_preserves_the_original_limit_and_first_terminal() {
    let request = request(64, 4);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    owner.tighten_steps(owner.performed() + 1).unwrap();
    assert!(
        owner
            .with_wire(
                &request,
                |k| table(&request.origins, k),
                super::super::super::super::assembly::admission::source::mapped
            )
            .is_err()
    );
    let spent = owner.performed();
    assert!(
        owner
            .with_wire(
                &request,
                |k| table(&request.origins, k),
                super::super::super::super::assembly::admission::source::mapped
            )
            .is_err()
    );
    assert_eq!(owner.performed(), spent);
    let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    probe.0.set(RenderControlStateV1::Cancelled);
    assert!(matches!(
        owner.with_wire(
            &request,
            |k| table(&request.origins, k),
            super::super::super::super::assembly::admission::source::mapped
        ),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
    probe.0.set(RenderControlStateV1::Invalidated);
    assert!(matches!(
        owner.poll(),
        Err(SourceTypeRenderErrorV1::Cancelled)
    ));
}
#[test]
fn task78_provenance_revision_stop_is_latched_inside_the_index_pass() {
    struct Inside {
        units: Cell<u64>,
        stop: Cell<RenderControlStateV1>,
    }
    impl RenderControlProbeV1 for Inside {
        fn poll(&self) -> RenderControlStateV1 {
            if self.units.get() >= 32 {
                self.stop.get()
            } else {
                RenderControlStateV1::Continue
            }
        }
    }
    let request = request(64, 4);
    for stop in [
        RenderControlStateV1::Cancelled,
        RenderControlStateV1::Invalidated,
    ] {
        let probe = Inside {
            units: Cell::new(0),
            stop: Cell::new(stop),
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: 1,
        };
        let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
        owner.work.count_units(&probe.units);
        let error = owner
            .with_wire(
                &request,
                |k| revisions(&request.origins, k),
                super::super::super::super::assembly::admission::source::mapped,
            )
            .unwrap_err();
        assert!(matches!(
            (stop, error),
            (
                RenderControlStateV1::Cancelled,
                SourceTypeRenderErrorV1::Cancelled
            ) | (
                RenderControlStateV1::Invalidated,
                SourceTypeRenderErrorV1::Invalidated
            )
        ));
        assert!(probe.units.get() > 0);
        probe.stop.set(if stop == RenderControlStateV1::Cancelled {
            RenderControlStateV1::Invalidated
        } else {
            RenderControlStateV1::Cancelled
        });
        assert!(matches!(
            (stop, owner.poll()),
            (
                RenderControlStateV1::Cancelled,
                Err(SourceTypeRenderErrorV1::Cancelled)
            ) | (
                RenderControlStateV1::Invalidated,
                Err(SourceTypeRenderErrorV1::Invalidated)
            )
        ));
    }
}
#[test]
fn task78_provenance_revision_one_less_cumulative_work_cannot_finish_the_index_pass() {
    let request = request(32, 4);
    let probe = Probe(Cell::new(RenderControlStateV1::Continue));
    let control = SourceRenderControlV1 {
        probe: &probe,
        max_work_between_polls: 1,
    };
    let mut measuring = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    for _ in 0..7 {
        measuring.unit().unwrap();
    }
    measuring
        .with_wire(
            &request,
            |k| revisions(&request.origins, k),
            super::super::super::super::assembly::admission::source::mapped,
        )
        .unwrap();
    let complete = measuring.performed();
    let mut limited = SourceTargetWorkV1::new(&request, &control, None).unwrap();
    for _ in 0..7 {
        limited.unit().unwrap();
    }
    limited.tighten_steps(complete - 1).unwrap();
    assert!(matches!(
        limited.with_wire(
            &request,
            |k| revisions(&request.origins, k),
            super::super::super::super::assembly::admission::source::mapped
        ),
        Err(SourceTypeRenderErrorV1::Rejected(RenderRejected {
            code: RenderRejectCode::Limit,
            ..
        }))
    ));
    assert!(limited.performed() <= complete - 1);
    let spent = limited.performed();
    assert!(
        limited
            .with_wire(
                &request,
                |k| revisions(&request.origins, k),
                super::super::super::super::assembly::admission::source::mapped
            )
            .is_err()
    );
    assert_eq!(limited.performed(), spent);
}
