//! The contract bundles the kits generate, and the fixtures their decode tests read.
//!
//! - `daemon`: what a daemon built on the kits answers over HTTP — the error body, the
//!   extension registry, snapshots, scoped tokens, event-stream tickets, extension events, and
//!   the navigation groups, and the menu (with the parity case `menuInput` → `menu`).
//!   TypeScript in `@learnwy/host`, Swift in `LwyDaemon`.
//! - `host`: the host bridge `lwy.host.v1`. TypeScript in `@learnwy/host`, Swift in `LwyWorkspace`.
//! - `offline_cache`: the offline extension cache layout. Swift in `LwyWorkspace`; lwy's
//!   installer uses the Rust module directly.
//! - `records`: the records route's listing. TypeScript in `@learnwy/host` (the web kit's records
//!   client); lwy's records handler uses the Rust types directly. No Apple client reads records,
//!   so there is no Swift output.

use crate::{
    ErrorBody, ErrorCode, ExtensionEntry, ExtensionEvent, ExtensionEventType,
    ExtensionFeatureEntry, ExtensionService, ExtensionSnapshot, ExtensionSnapshotFile, FeatureUi,
    HOST_PROTOCOL, HostCallInit, HostCallResult, HostCancel, HostContent, HostDownloadOutcome,
    HostEvent, HostEventMessage, HostMessageKind, HostMethod, HostMode, HostPresentation,
    HostReply, HostRequest, Menu, NavGroup, OFFLINE_CACHE_BUNDLES, OFFLINE_CACHE_MENU,
    OFFLINE_CACHE_REGISTRY, OFFLINE_CACHE_ROOT, OFFLINE_CACHE_STAGING_PREFIX, OfflineCachePaths,
    RecordEntry, RecordListing, ScopedToken, StreamTicket,
};
use lwy_codegen::Bundle;
use serde_json::json;
use std::collections::BTreeMap;

pub mod menu_case;

fn feature(id: &str, ui: FeatureUi, offline: bool) -> ExtensionFeatureEntry {
    ExtensionFeatureEntry {
        id: id.into(),
        menu: "Algorithm Lab".into(),
        path: format!("/ext/{id}/{id}.html?tool=json#top"),
        group: NavGroup::Learn.as_str().into(),
        order: 2,
        icon: Some("flask".into()),
        titles: BTreeMap::from([("zh-CN".to_owned(), "Lab".to_owned())]),
        needs: "daemon".into(),
        ui,
        offline,
        snapshot: offline.then(|| "3f2a".into()),
    }
}

/// A registry body with an offline, a service, and a route feature, and an empty extension.
fn registry() -> Vec<ExtensionEntry> {
    let minimal_feature = ExtensionFeatureEntry {
        icon: None,
        titles: BTreeMap::new(),
        snapshot: None,
        ..feature("canteen", FeatureUi::Service, false)
    };
    vec![
        ExtensionEntry {
            id: "lab".into(),
            boundary: "lab".into(),
            edition: "personal".into(),
            service: Some(ExtensionService {
                host: "127.0.0.1".into(),
                port: 4610,
                serve: Some("lab".into()),
                listening: false,
            }),
            features: vec![
                feature("algorithm-lab", FeatureUi::Static, true),
                minimal_feature,
                feature("history", FeatureUi::Route, false),
            ],
        },
        ExtensionEntry {
            id: "empty".into(),
            boundary: "self".into(),
            edition: "personal".into(),
            service: None,
            features: Vec::new(),
        },
    ]
}

/// The daemon bundle.
pub fn daemon() -> Bundle {
    Bundle::new()
        .add::<ErrorBody>()
        .add::<ExtensionEntry>()
        .add::<ExtensionSnapshot>()
        .add::<ScopedToken>()
        .add::<StreamTicket>()
        .add::<ExtensionEvent>()
        .add::<NavGroup>()
        .add::<Menu>()
        .fixture(
            "errorBody",
            &ErrorBody::new(ErrorCode::Conflict, "the feature workspace is not ready")
                .with_detail("worktree missing")
                .with_fix("run `lwy feature update`")
                .with_check("worktree"),
        )
        .fixture(
            "errorBodyMinimal",
            &ErrorBody::new(ErrorCode::NotFound, "unknown extension"),
        )
        .fixture("registry", &registry())
        .fixture(
            "snapshot",
            &ExtensionSnapshot {
                hash: "3f2a".into(),
                files: vec![
                    ExtensionSnapshotFile {
                        path: "index.html".into(),
                        size: 812,
                    },
                    ExtensionSnapshotFile {
                        path: "assets/app.js".into(),
                        size: 40_960,
                    },
                ],
            },
        )
        .fixture(
            "scopedToken",
            &ScopedToken {
                token: "ab".repeat(32),
                expires_in: 3600,
            },
        )
        .fixture(
            "streamTicket",
            &StreamTicket {
                ticket: "cd".repeat(16),
                expires_in: 30,
            },
        )
        .fixture(
            "storeChanged",
            &ExtensionEvent {
                extension: "lab".into(),
                kind: ExtensionEventType::StoreChanged,
                key: Some("draft".into()),
            },
        )
        .fixture("navOrder", &NavGroup::ORDER)
        .fixture("menuInput", &menu_case::menu_input())
        .fixture("menu", &menu_case::menu())
}

/// The host bridge bundle.
pub fn host() -> Bundle {
    let request = |id: u64, method: HostMethod, args: Vec<serde_json::Value>| HostRequest {
        lwy_host: HOST_PROTOCOL.into(),
        kind: HostMessageKind::Request,
        id,
        call_key: None,
        method,
        args,
    };
    Bundle::new()
        .constant(
            "HOST_PROTOCOL",
            "hostProtocol",
            HOST_PROTOCOL,
            "The protocol identifier every wire message carries in `lwyHost`.",
        )
        .add::<HostMethod>()
        .add::<HostPresentation>()
        .add::<HostCallInit>()
        .add::<HostCallResult>()
        .add::<HostContent>()
        .add::<HostDownloadOutcome>()
        .add::<HostEvent>()
        .add::<HostCancel>()
        .add::<HostRequest>()
        .add::<HostReply>()
        .add::<HostEventMessage>()
        .fixture("methods", &HostMethod::ALL)
        .fixture(
            "cancel",
            &HostCancel {
                lwy_host: HOST_PROTOCOL.into(),
                kind: HostMessageKind::Cancel,
                id: 7,
                call_key: "synthetic-document:7".into(),
            },
        )
        .fixture(
            "cancellableCallRequest",
            &HostRequest {
                call_key: Some("synthetic-document:7".into()),
                ..request(7, HostMethod::Call, vec![json!("/api/example"), json!({})])
            },
        )
        .fixture(
            "presentation",
            &HostPresentation {
                mode: Some(HostMode::Dark),
                palette: Some("tide".into()),
                language: Some("zh-CN".into()),
                region: Some("CN".into()),
                time_zone: Some("Asia/Shanghai".into()),
                currency: Some("system".into()),
                measurement: Some("metric".into()),
                temperature: Some("system".into()),
                hour_cycle: Some("h23".into()),
                week_start: Some("monday".into()),
            },
        )
        .fixture(
            "callRequest",
            &request(
                7,
                HostMethod::Call,
                vec![
                    json!("/api/ext/lab/store/draft"),
                    serde_json::to_value(HostCallInit {
                        method: Some("PUT".into()),
                        headers: Some(BTreeMap::from([(
                            "content-type".to_owned(),
                            "application/json".to_owned(),
                        )])),
                        body: Some("{\"n\":1}".into()),
                    })
                    .expect("serializes"),
                ],
            ),
        )
        .fixture(
            "storeSetRequest",
            &request(
                8,
                HostMethod::StoreSet,
                vec![json!("draft"), json!({ "n": 1 })],
            ),
        )
        .fixture(
            "clipboardRequest",
            &request(
                10,
                HostMethod::ClipboardWrite,
                vec![
                    serde_json::to_value(HostContent {
                        mime: "text/plain".into(),
                        text: Some("copied text".into()),
                        base64: None,
                    })
                    .expect("serializes"),
                ],
            ),
        )
        .fixture(
            "downloadRequest",
            &request(
                11,
                HostMethod::Download,
                vec![
                    json!("qr.png"),
                    serde_json::to_value(HostContent {
                        mime: "image/png".into(),
                        text: None,
                        base64: Some("iVBORw0KGgo=".into()),
                    })
                    .expect("serializes"),
                ],
            ),
        )
        .fixture(
            "downloadReply",
            &HostReply {
                lwy_host: HOST_PROTOCOL.into(),
                kind: HostMessageKind::Reply,
                id: 11,
                call_key: None,
                ok: true,
                result: Some(serde_json::to_value(HostDownloadOutcome::Saved).expect("serializes")),
                error: None,
            },
        )
        .fixture(
            "reply",
            &HostReply {
                lwy_host: HOST_PROTOCOL.into(),
                kind: HostMessageKind::Reply,
                id: 7,
                call_key: None,
                ok: true,
                result: Some(
                    serde_json::to_value(HostCallResult {
                        status: 204,
                        headers: BTreeMap::new(),
                        body: String::new(),
                    })
                    .expect("serializes"),
                ),
                error: None,
            },
        )
        .fixture(
            "failure",
            &HostReply {
                lwy_host: HOST_PROTOCOL.into(),
                kind: HostMessageKind::Reply,
                id: 9,
                call_key: None,
                ok: false,
                result: None,
                error: Some("unknown host method".into()),
            },
        )
        .fixture(
            "event",
            &HostEventMessage {
                lwy_host: HOST_PROTOCOL.into(),
                kind: HostMessageKind::Event,
                event: HostEvent::forwarded(
                    ExtensionEventType::StoreChanged,
                    serde_json::to_value(ExtensionEvent {
                        extension: "lab".into(),
                        kind: ExtensionEventType::StoreChanged,
                        key: Some("draft".into()),
                    })
                    .expect("serializes"),
                ),
            },
        )
}

/// The offline extension cache layout bundle: its names as constants, the paths of one bundle,
/// and the registry file as a writer saves it.
pub fn offline_cache() -> Bundle {
    Bundle::new()
        .constant(
            "OFFLINE_CACHE_ROOT",
            "root",
            OFFLINE_CACHE_ROOT,
            "The cache root, relative to the platform's application support directory.",
        )
        .constant(
            "OFFLINE_CACHE_BUNDLES",
            "bundlesDirectory",
            OFFLINE_CACHE_BUNDLES,
            "The directory under the root that holds every bundle by snapshot hash.",
        )
        .constant(
            "OFFLINE_CACHE_REGISTRY",
            "registryFile",
            OFFLINE_CACHE_REGISTRY,
            "The saved registry under the root: the `/api/extensions` body as served.",
        )
        .constant(
            "OFFLINE_CACHE_MENU",
            "menuFile",
            OFFLINE_CACHE_MENU,
            "The saved menu under the root: the `/api/menu` body as served.",
        )
        .constant(
            "OFFLINE_CACHE_STAGING_PREFIX",
            "stagingPrefix",
            OFFLINE_CACHE_STAGING_PREFIX,
            "The name prefix of a bundle being written, inside the bundles directory.",
        )
        .add::<OfflineCachePaths>()
        .fixture("paths", &OfflineCachePaths::for_hash("3f2a"))
        .fixture("registry", &registry())
}

/// The records bundle: a listing with a dated and an undated entry, and an empty one.
pub fn records() -> Bundle {
    Bundle::new()
        .add::<RecordListing>()
        .fixture(
            "listing",
            &RecordListing {
                boundary: "self".into(),
                collection: "notes".into(),
                entries: vec![
                    RecordEntry {
                        key: "a-1".into(),
                        bytes: 812,
                        modified_ms: Some(1_790_000_000_000),
                    },
                    RecordEntry {
                        key: "b.2".into(),
                        bytes: 2,
                        modified_ms: None,
                    },
                ],
                truncated: false,
            },
        )
        .fixture(
            "emptyListing",
            &RecordListing {
                boundary: "self".into(),
                collection: "notes".into(),
                entries: Vec::new(),
                truncated: false,
            },
        )
}
