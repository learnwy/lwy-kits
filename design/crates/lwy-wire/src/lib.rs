//! lwy-wire — the wire contracts the lwy kits share across Rust, TypeScript, and Swift.
//!
//! These are the contracts a kit consumes, so they belong below every kit: the HTTP error body
//! (served by `lwy-server`, read by `@learnwy/host` and `LwyDaemon`), the extension host's HTTP
//! shapes (registry, snapshot, scoped token, events), the navigation group vocabulary, and the
//! host bridge `lwy.host.v1` (`@learnwy/host` and `LwyWorkspace`), and the offline extension cache
//! layout (`LwyWorkspace` and lwy's installer), and the records route's listing (`@learnwy/host`
//! and lwy's records handler). Each type here is the single
//! source: `lwy-wire-gen` renders it (through `lwy-codegen`) into the kits, whose tests check
//! their committed copies equal a fresh render and decode the fixtures rendered here.
//! A product's own contracts live in the product and use `lwy-codegen` the same way.
//!
//! lib.rs is a facade; logic lives in modules:
//! - `bundles`    — which types each generated file carries, and the fixtures
//! - `error`      — `ErrorBody` and `ErrorCode`
//! - `extensions` — the extension host's HTTP shapes
//! - `host`       — `lwy.host.v1`
//! - `navigation` — `nav` (`NavGroup`) and `menu` (the assembled menu every client renders)
//! - `offline_cache` — the offline extension cache layout
//! - `output`        — the named outputs of `lwy-wire-gen`
//! - `records`       — the records route's listing (`RecordListing`, `RecordEntry`)

#![deny(missing_docs)]

pub mod bundles;
pub mod error;
pub mod extension;
pub mod host;
pub mod navigation;
pub mod output;
pub mod records;

// Preserve the public module paths lwy_wire::menu / lwy_wire::nav.
pub use extension::{extensions, offline_cache};
pub use navigation::{menu, nav};

pub use error::{ErrorBody, ErrorCode};
pub use extension::extensions::{
    ExtensionEntry, ExtensionEvent, ExtensionEventType, ExtensionFeatureEntry, ExtensionService,
    ExtensionSnapshot, ExtensionSnapshotFile, FeatureUi, ScopedToken, StreamTicket,
};
pub use extension::offline_cache::{
    OFFLINE_CACHE_BUNDLES, OFFLINE_CACHE_MENU, OFFLINE_CACHE_REGISTRY, OFFLINE_CACHE_ROOT,
    OFFLINE_CACHE_STAGING_PREFIX, OfflineCachePaths,
};
pub use host::{
    HOST_CONTENT_MAX_BYTES, HOST_PROTOCOL, HostCallInit, HostCallResult, HostCancel, HostContent,
    HostDownloadOutcome, HostEvent, HostEventMessage, HostMessageKind, HostMethod, HostMode,
    HostPresentation, HostReply, HostRequest,
};
pub use navigation::menu::{Menu, MenuGroup, MenuItem};
pub use navigation::nav::NavGroup;
pub use output::Output;
pub use records::{RecordEntry, RecordListing};
