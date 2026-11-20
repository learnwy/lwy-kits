//! Typed materialization ownership, limit and iterative-cleanup regressions.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::super::kernel::Kernel;
use super::super::codec::wire_read::Reader;
use super::super::codec::wire_stack::Stack;
use super::super::codec::wire_write::{Writer, encode};
use super::super::wire::{Cleanup, wire_record};
use super::super::{wire::Wire, wire_materialize::materialize};
use crate::semantic::{
    graph::*,
    render_control::*,
    request::DeclType,
    target_binding_plan::{BindingChannelPayloadV1, BindingChannelV1, BindingControlPlanV1},
    target_types::TargetTypeRefV1,
};
use std::cell::Cell;

#[derive(Debug, PartialEq)]
pub(in crate::semantic::target_resource) struct Value {
    pub(in crate::semantic::target_resource) text: String,
    optional: Option<Vec<String>>,
    flags: Vec<bool>,
    signed: i32,
    unsigned: u64,
    tree: DeclType,
    target: TargetTypeRefV1,
    control: BindingControlPlanV1,
}
wire_record!(Value;text:String,optional:Option<Vec<String>>,flags:Vec<bool>,signed:i32,unsigned:u64,tree:DeclType,target:TargetTypeRefV1,control:BindingControlPlanV1);
pub(in crate::semantic::target_resource) struct Guard<T: Wire>(
    pub(in crate::semantic::target_resource) Option<T>,
    pub(in crate::semantic::target_resource) Cleanup,
);
impl<T: Wire> Drop for Guard<T> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            value.discard(&mut self.1);
        }
    }
}
fn symbol() -> RenderSymbolId {
    RenderSymbolId {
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
            path: vec!["types".into()],
        },
        declaration_path: vec!["Frame".into()],
        kind: DeclarationKind::Record,
        occurrence: Some(7),
    }
}
pub(in crate::semantic::target_resource) fn value() -> Value {
    Value {
        target: TargetTypeRefV1::Library {
            declaration: symbol(),
            arguments: vec![TargetTypeRefV1::Graph(TypeId(7))],
        },
        control: BindingControlPlanV1 {
            frame: symbol(),
            channels: vec![BindingChannelV1 {
                index: 0,
                origin: OriginId(7),
                payload: BindingChannelPayloadV1::NativeEvent {
                    contract: Revision {
                        component: "event".into(),
                        major: 1,
                        minor: 0,
                        patch: 0,
                        content: Digest("1".repeat(64)),
                    },
                    protocol_symbol: "event".into(),
                    completion_member: "complete".into(),
                    disposal_member: "dispose".into(),
                },
            }],
            types: vec![],
        },
        text: "\"\\\n\0漢😀".into(),
        optional: Some(vec![]),
        flags: vec![true, false],
        signed: i32::MIN,
        unsigned: u64::MAX,
        tree: DeclType::Tuple(vec![
            DeclType::Parameter(3),
            DeclType::Tuple(vec![DeclType::SelfType]),
        ]),
    }
}
pub(in crate::semantic::target_resource) fn control() -> SourceRenderControlV1<'static> {
    SourceRenderControlV1 {
        probe: &super::super::super::assembly::admission::admit::Continue,
        max_work_between_polls: 1,
    }
}
#[test]
fn typed_materialization_preserves_canonical_values_and_independent_ownership() {
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let original = value();
    let expected = k.key(&original).unwrap();
    let (copy, cleanup) = k.materialize_with_cleanup(&original).unwrap();
    let mut copy = Guard(Some(copy), cleanup);
    assert_eq!(copy.0.as_ref().unwrap(), &original);
    assert_eq!(k.key(copy.0.as_ref().unwrap()).unwrap(), expected);
    copy.0.as_mut().unwrap().text.push('x');
    copy.0.as_mut().unwrap().control.channels.clear();
    copy.0.as_mut().unwrap().target = TargetTypeRefV1::Graph(TypeId(9));
    copy.0.as_mut().unwrap().tree = DeclType::SelfType;
    assert_eq!(original, value());
    for optional in [None, Some(vec![]), Some(vec![String::new()])] {
        let mut original = value();
        original.optional = optional;
        let (copy, cleanup) = k.materialize_with_cleanup(&original).unwrap();
        let copy = Guard(Some(copy), cleanup);
        assert_eq!(copy.0.as_ref().unwrap(), &original);
    }
    // The byte ceiling still rejects exactly the same typed value.
    k.bytes = expected.len() as u64 - 1;
    assert!(matches!(
        k.materialize_with_cleanup(&original),
        Err(E::Limit)
    ));
    k.bytes = expected.len() as u64;
    assert!(k.materialize_with_cleanup(&original).is_ok());
}
#[test]
fn typed_materialization_avoids_byte_parser_work_and_retains_limits() {
    let input = "x".repeat(8192);
    let mut work = RenderWorkV1::new(control(), 32_768).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000_000,
    };
    let (copy, cleanup) = k.materialize_with_cleanup(&input).unwrap();
    let copy = Guard(Some(copy), cleanup);
    assert_eq!(copy.0.as_ref().unwrap(), &input);
    let mut work = RenderWorkV1::new(control(), 32_768).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 10_000_000,
    };
    let bytes = k.key(&input).unwrap();
    assert!(matches!(
        k.decode_with_cleanup::<String>(&bytes),
        Err(E::Limit)
    ));
}
#[test]
fn typed_materialization_cleans_deep_partial_values_and_latches_control() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let mut input = DeclType::SelfType;
            for _ in 0..10_000 {
                input = DeclType::Tuple(vec![input]);
            }
            let mut cleanup = Cleanup::new(20_001).unwrap();
            // Guard the original too: failure must never fall back to recursive Drop.
            let input = Guard(
                Some(input),
                std::mem::replace(&mut cleanup, Cleanup::empty()),
            );
            let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
            let document = materialize(input.0.as_ref().unwrap(), 10_000_000, &mut work).unwrap();
            let mut reader = Reader::new(document, &mut work).unwrap();
            let copy = reader.decode::<DeclType>().unwrap();
            let copy = Guard(Some(copy), reader.take_cleanup());
            drop(copy);
            drop(reader);
            for budget in [1, 100, 10_000, 300_000] {
                let mut work = RenderWorkV1::new(control(), budget).unwrap();
                let mut k = Kernel {
                    work: &mut work,
                    bytes: 10_000_000,
                };
                assert!(matches!(
                    k.materialize_with_cleanup(input.0.as_ref().unwrap()),
                    Err(E::Limit)
                ));
            }
            struct Probe<'a> {
                units: &'a Cell<u64>,
                threshold: u64,
                state: RenderControlStateV1,
            }
            impl RenderControlProbeV1 for Probe<'_> {
                fn poll(&self) -> RenderControlStateV1 {
                    if self.units.get() >= self.threshold {
                        self.state
                    } else {
                        RenderControlStateV1::Continue
                    }
                }
            }
            // Measure the actual typed traversal so each stop occurs during
            // guarded Reader reconstruction, rather than before useful work.
            let units = Cell::new(0);
            let mut work = RenderWorkV1::new(control(), 10_000_000).unwrap();
            work.count_units(&units);
            let document = materialize(input.0.as_ref().unwrap(), 10_000_000, &mut work).unwrap();
            drop(document);
            let threshold = units.get() + 100;
            for state in [
                RenderControlStateV1::Cancelled,
                RenderControlStateV1::Invalidated,
            ] {
                units.set(0);
                let probe = Probe {
                    units: &units,
                    threshold,
                    state,
                };
                let mut work = RenderWorkV1::new(
                    SourceRenderControlV1 {
                        probe: &probe,
                        max_work_between_polls: 1,
                    },
                    10_000_000,
                )
                .unwrap();
                work.count_units(&units);
                let mut k = Kernel {
                    work: &mut work,
                    bytes: 10_000_000,
                };
                assert!(matches!(
                    k.materialize_with_cleanup(input.0.as_ref().unwrap()),
                    Err(E::Limit)
                ));
                assert!(matches!(
                    (state, k.work.poll()),
                    (
                        RenderControlStateV1::Cancelled,
                        Err(SourceTypeRenderErrorV1::Cancelled)
                    ) | (
                        RenderControlStateV1::Invalidated,
                        Err(SourceTypeRenderErrorV1::Invalidated)
                    )
                ));
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
