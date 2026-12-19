//! The extension host's HTTP contract (lwy arch/21): the registry (`GET /api/extensions`), an
//! offline bundle's snapshot (`GET /api/extensions/<feature>/snapshot`), a scoped-token mint
//! (`POST /api/ext/<extension>/token`), and the events of one extension
//! (`GET /api/ext/<extension>/events`, server-sent, one [`ExtensionEvent`] per message).
//!
//! The store (`/api/ext/<extension>/store/<key>`) carries the page's own JSON documents: `GET`
//! answers 200 with the document or 404 when the key is absent, `PUT` and `DELETE` answer 204
//! (a delete of an absent key too), and every refusal is an [`crate::ErrorBody`].

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One extension: the package that declared it, its boundary, its service, and the navigation
/// features it contributes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionEntry {
    /// The declaring package's id.
    pub id: String,
    /// The boundary that mounts the package.
    pub boundary: String,
    /// The boundary's edition (`public`, `personal`, `internal`).
    pub edition: String,
    /// The boundary service this package serves, when it serves one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<ExtensionService>,
    /// The hosted features, in manifest order.
    pub features: Vec<ExtensionFeatureEntry>,
}

/// A boundary service as the registry reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionService {
    /// The address the service listens on.
    pub host: String,
    /// Its TCP port.
    pub port: u16,
    /// The package the service serves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serve: Option<String>,
    /// Whether something accepts TCP on the address right now (not proof of health).
    pub listening: bool,
}

/// How a hosted feature's page is served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FeatureUi {
    /// Proxied through the boundary service.
    Service,
    /// A static bundle served under `/ext/<feature>/`.
    Static,
    /// A daemon route of its own.
    Route,
}

/// One hosted feature: the shell opens `path` on the daemon and places the entry in `group`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionFeatureEntry {
    /// The feature id, unique across boundaries.
    pub id: String,
    /// The wire-language title, used when `titles` has no entry for the client's locale.
    pub menu: String,
    /// The page's absolute path on the daemon origin, with any query and fragment.
    pub path: String,
    /// The navigation group the manifest names (a `NavGroup` value; a client places an unknown
    /// one in its compatibility group).
    pub group: String,
    /// Position within the group.
    pub order: i32,
    /// The semantic icon id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Titles by language tag.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub titles: BTreeMap<String, String>,
    /// What the feature needs to work (`daemon`, `service`, `none`).
    pub needs: String,
    /// How the page is served.
    pub ui: FeatureUi,
    /// Whether a client may cache the static bundle and open it without the daemon.
    pub offline: bool,
    /// Content hash of an offline static bundle; absent for service-backed or unreadable
    /// bundles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
}

/// One file of a bundle snapshot, relative to the bundle root, with forward slashes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionSnapshotFile {
    /// The path under the bundle root.
    pub path: String,
    /// Its size in bytes.
    pub size: u64,
}

/// An offline bundle's identity and file list; a client fetches each file from
/// `/ext/<feature>/<path>` and keeps the bundle under `hash`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionSnapshot {
    /// The content hash over every path and byte.
    pub hash: String,
    /// The files, in hashing order.
    pub files: Vec<ExtensionSnapshotFile>,
}

/// A token scoped to one extension, minted for a host on its page's behalf.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ScopedToken {
    /// The bearer token.
    pub token: String,
    /// Seconds until it expires. A daemon restart invalidates it sooner; a host mints once more
    /// on a 401.
    pub expires_in: u64,
}

/// A one-use ticket for one extension's event stream (`POST /api/ext/<id>/events/ticket` with the
/// primary or that extension's scoped token as the bearer). The host passes it once as `?ticket=`
/// on `GET /api/ext/<id>/events`, so no token ever rides in a URL; every reconnect mints another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StreamTicket {
    /// The ticket, valid for one stream request to the extension it was minted for.
    pub ticket: String,
    /// Seconds until the ticket expires unused.
    pub expires_in: u64,
}

/// The kind of an extension event; also the server-sent event's `event:` name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum ExtensionEventType {
    /// A store key was written or deleted.
    #[serde(rename = "store.changed")]
    StoreChanged,
}

impl ExtensionEventType {
    /// The wire spelling (`store.changed`).
    pub fn as_str(self) -> &'static str {
        match self {
            ExtensionEventType::StoreChanged => "store.changed",
        }
    }
}

/// One event pushed to the pages of an extension. A host forwards it to its pages as the host
/// event `{ type, data }` whose `data` is this object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExtensionEvent {
    /// The extension whose pages receive it.
    pub extension: String,
    /// What happened.
    #[serde(rename = "type")]
    pub kind: ExtensionEventType,
    /// The store key, for `store.changed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}
