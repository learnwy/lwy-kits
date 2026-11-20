//! Test-only witnesses for actual Range encoding and hashing work, never telemetry.
use super::super::super::{
    kernel::Kernel, wire::codec::wire_write, SourceTargetWorkV1,
};
use super::companion::{range_module_artifact_v1, range_module_artifact_with_work_v1};
use super::source::mapped;
use crate::semantic::{graph::*, range_protocol::*, render_control::*, request::*};
use std::cell::Cell;
struct Probe<'a> {
    units: &'a Cell<u64>,
    last: Cell<u64>,
    max_gap: Cell<u64>,
    stop: u64,
    state: RenderControlStateV1,
}
impl RenderControlProbeV1 for Probe<'_> {
    fn poll(&self) -> RenderControlStateV1 {
        let units = self.units.get();
        self.max_gap
            .set(self.max_gap.get().max(units - self.last.get()));
        self.last.set(units);
        if units >= self.stop {
            self.state
        } else {
            RenderControlStateV1::Continue
        }
    }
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
fn api() -> RangeModuleApiV1 {
    RangeModuleApiV1 {
        ranges: vec![RangeTypeApiV1 {
            range: TypeId(17),
            identity: ConcreteTypeIdentity {
                declaration: RenderSymbolId {
                    module: ModuleId {
                        package: PackageInstanceId {
                            name: "fixture".into(),
                            version: SemVersion {
                                major: 1,
                                minor: 0,
                                patch: 0,
                                prerelease: None,
                                build: None,
                            },
                            source: Digest("0".repeat(64)),
                        },
                        path: vec!["fixture".into()],
                    },
                    declaration_path: vec!["x".repeat(4096)],
                    kind: DeclarationKind::BuiltinType,
                    occurrence: None,
                },
                type_arguments: vec![TypeId(2)],
                const_arguments: vec![],
                argument_order: vec![crate::semantic::graph::NominalArgumentV1::Type],
            },
            protocol: revision(),
            operations: vec![],
        }],
    }
}
#[derive(Clone, Copy)]
enum Phase {
    Encoding,
    Hashing,
}
fn run(
    phase: Phase,
    api: &RangeModuleApiV1,
    encoded: &[u8],
    work: &mut RenderWorkV1<'_>,
) -> Result<usize, SourceTypeRenderErrorV1> {
    match phase {
        Phase::Encoding => match wire_write::encode(api, 1_000_000, work) {
            Ok(bytes) => Ok(bytes.len()),
            Err(error) => work.reject(mapped(error)),
        },
        Phase::Hashing => render_digest_v1(encoded, work).map(|_| encoded.len()),
    }
}
#[test]
fn real_encoding_and_hashing_enforce_semantic_byte_work_and_poll_gaps() {
    let api = api();
    let limits = RenderLimits {
        type_nodes: 64,
        artifact_files: 8,
        artifact_bytes: 1_000_000,
        steps: 10_000_000,
    };
    let encoded = range_module_artifact_v1(&api, "range.json", &limits)
        .unwrap()
        .bytes;
    assert!(encoded.len() > 4096);
    for interval in [1, 256] {
        for phase in [Phase::Encoding, Phase::Hashing] {
            let units = Cell::new(0);
            let probe = Probe {
                units: &units,
                last: Cell::new(0),
                max_gap: Cell::new(0),
                stop: u64::MAX,
                state: RenderControlStateV1::Continue,
            };
            let control = SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: interval,
            };
            let mut work = RenderWorkV1::new(control, limits.steps).unwrap();
            work.count_units(&units);
            let bytes = run(phase, &api, &encoded, &mut work).unwrap() as u64;
            work.poll().unwrap();
            assert_eq!(units.get(), work.performed());
            match phase {
                // Sizing and actual byte emission each admit every output byte.
                Phase::Encoding => assert!(units.get() >= 2 * bytes),
                // SHA-256 input bytes and the complete 64-byte lowercase hex output.
                Phase::Hashing => assert_eq!(units.get(), bytes + 64),
            }
            assert!(probe.max_gap.get() <= u64::from(interval));
        }
    }
}
#[test]
fn both_control_channels_stop_inside_each_real_kernel_at_both_intervals() {
    let api = api();
    let limits = RenderLimits {
        type_nodes: 64,
        artifact_files: 8,
        artifact_bytes: 1_000_000,
        steps: 10_000_000,
    };
    let encoded = range_module_artifact_v1(&api, "range.json", &limits)
        .unwrap()
        .bytes;
    let stop = encoded.len() as u64 / 2;
    for interval in [1, 256] {
        for phase in [Phase::Encoding, Phase::Hashing] {
            for state in [
                RenderControlStateV1::Cancelled,
                RenderControlStateV1::Invalidated,
            ] {
                let units = Cell::new(0);
                let probe = Probe {
                    units: &units,
                    last: Cell::new(0),
                    max_gap: Cell::new(0),
                    stop,
                    state,
                };
                let control = SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: interval,
                };
                let observed = {
                    let mut work = RenderWorkV1::new(control, limits.steps).unwrap();
                    work.count_units(&units);
                    let expected = if state == RenderControlStateV1::Cancelled {
                        SourceTypeRenderErrorV1::Cancelled
                    } else {
                        SourceTypeRenderErrorV1::Invalidated
                    };
                    assert_eq!(run(phase, &api, &encoded, &mut work), Err(expected.clone()));
                    assert!(units.get() >= stop && units.get() <= stop + u64::from(interval));
                    assert!(
                        units.get() < encoded.len() as u64,
                        "stopped before a full input/output pass"
                    );
                    assert!(probe.max_gap.get() <= u64::from(interval));
                    let observed = probe.last.get();
                    assert_eq!(work.poll(), Err(expected));
                    observed
                };
                assert_eq!(probe.last.get(), observed);
            }
        }
    }
}
fn request() -> TypeEmissionRequest {
    TypeEmissionRequest {
        graph: SemanticTypeGraph {
            schema: "lwy.semantic-types".into(),
            major: 1,
            minor: 0,
            semantics: revision(),
            nodes: vec![],
            roots: vec![],
            aliases: vec![],
        },
        dialect: Dialect::TypeScript,
        module_names: vec![],
        native_exports: vec![],
        codecs: vec![],
        helper_contracts: vec![],
        origins: OriginTable {
            schema: "lwy.origins".into(),
            major: 1,
            minor: 0,
            snapshot: Digest("0".repeat(64)),
            entries: vec![],
            mappings: vec![],
        },
        limits: RenderLimits {
            type_nodes: 64,
            artifact_files: 8,
            artifact_bytes: 1_000_000,
            steps: 10_000_000,
        },
    }
}
#[test]
fn public_companion_keeps_phase_work_and_stops_inside_encoding_and_hashing() {
    let request = request();
    let api = api();
    let path = "range.json";
    let expected = range_module_artifact_v1(&api, path, &request.limits).unwrap();
    let bytes = expected.bytes.len() as u64;
    for interval in [1, 256] {
        let units = Cell::new(0);
        let probe = Probe {
            units: &units,
            last: Cell::new(0),
            max_gap: Cell::new(0),
            stop: u64::MAX,
            state: RenderControlStateV1::Continue,
        };
        let control = SourceRenderControlV1 {
            probe: &probe,
            max_work_between_polls: interval,
        };
        // Measure real kernel work, never poll positions or copied offsets.
        let (path_work, encoding_work) = {
            let mut measured = RenderWorkV1::new(control, request.limits.steps).unwrap();
            Kernel {
                work: &mut measured,
                bytes: request.limits.artifact_bytes,
            }
            .path(path)
            .unwrap();
            let path_work = measured.performed();
            let encoded =
                wire_write::encode(&api, request.limits.artifact_bytes, &mut measured).unwrap();
            assert_eq!(encoded, expected.bytes);
            let encoding_work = measured.performed() - path_work;
            (path_work, encoding_work)
        };
        let hash_start = path_work + encoding_work;
        {
            let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
            owner.work.count_units(&units);
            assert_eq!(
                range_module_artifact_with_work_v1(&api, path, &mut owner).unwrap(),
                expected
            );
            // Two measured phases plus every hash/hex byte and every copied path byte.
            assert_eq!(
                owner.performed(),
                hash_start + bytes + 64 + path.len() as u64
            );
            assert_eq!(units.get(), owner.performed());
            assert!(probe.max_gap.get() <= u64::from(interval));
        }
        for start in [path_work, hash_start] {
            let stop = start + bytes / 2;
            for state in [
                RenderControlStateV1::Cancelled,
                RenderControlStateV1::Invalidated,
            ] {
                let units = Cell::new(0);
                let probe = Probe {
                    units: &units,
                    last: Cell::new(0),
                    max_gap: Cell::new(0),
                    stop,
                    state,
                };
                let control = SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: interval,
                };
                let mut owner = SourceTargetWorkV1::new(&request, &control, None).unwrap();
                owner.work.count_units(&units);
                let expected_error = if state == RenderControlStateV1::Cancelled {
                    SourceTypeRenderErrorV1::Cancelled
                } else {
                    SourceTypeRenderErrorV1::Invalidated
                };
                assert_eq!(
                    range_module_artifact_with_work_v1(&api, path, &mut owner),
                    Err(expected_error)
                );
                assert!(units.get() >= stop && units.get() <= stop + u64::from(interval));
                assert!(
                    units.get() < start + bytes,
                    "interior stop in the selected production phase"
                );
                assert!(probe.max_gap.get() <= u64::from(interval));
            }
        }
    }
}
