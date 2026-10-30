//! The host bridge `lwy.host.v1` (lwy arch/21): what an extension page and its host (the
//! web app's shell around an iframe, or a native web view) exchange over a message channel.
//!
//! A page sends [`HostRequest`]s; the host answers each with a [`HostReply`] carrying the same
//! `id`, and pushes [`HostEventMessage`]s (`store.changed` when the extension's store changes).
//! Arguments per method: `presentation()`; `call(path, init?: HostCallInit)` →
//! [`HostCallResult`]; `store.get(key)` → the JSON document or nothing; `store.set(key, value)`;
//! `store.delete(key)`; `notify(title, body?)`; `open(url)`; `clipboard.write(content:
//! HostContent)`; `download(name, content: HostContent)` → [`HostDownloadOutcome`]. A request
//! naming any other method is answered `ok: false` and never dispatched.
//!
//! [`HostContent`] carries exactly one of `text` or `base64`; a host refuses content with both,
//! neither, or more than [`HOST_CONTENT_MAX_BYTES`] bytes, and a `download` name that is empty
//! or contains a path separator.

use crate::ExtensionEventType;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The protocol identifier every message carries in `lwyHost`.
pub const HOST_PROTOCOL: &str = "lwy.host.v1";

/// The most bytes a host accepts in one [`HostContent`] (16 MiB, decoded).
pub const HOST_CONTENT_MAX_BYTES: usize = 16 * 1024 * 1024;

/// The closed set of request methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum HostMethod {
    /// The presentation the host asks the page to follow.
    #[serde(rename = "presentation")]
    Presentation,
    /// A daemon call made by the host with the extension's scoped token.
    #[serde(rename = "call")]
    Call,
    /// Read one store key.
    #[serde(rename = "store.get")]
    StoreGet,
    /// Write one store key.
    #[serde(rename = "store.set")]
    StoreSet,
    /// Delete one store key.
    #[serde(rename = "store.delete")]
    StoreDelete,
    /// Show a notice to the person.
    #[serde(rename = "notify")]
    Notify,
    /// Open an external URL outside the page.
    #[serde(rename = "open")]
    Open,
    /// Put text or an image on the system clipboard.
    #[serde(rename = "clipboard.write")]
    ClipboardWrite,
    /// Offer content as a file the person saves.
    #[serde(rename = "download")]
    Download,
}

impl HostMethod {
    /// Every method, in contract order.
    pub const ALL: [HostMethod; 9] = [
        HostMethod::Presentation,
        HostMethod::Call,
        HostMethod::StoreGet,
        HostMethod::StoreSet,
        HostMethod::StoreDelete,
        HostMethod::Notify,
        HostMethod::Open,
        HostMethod::ClipboardWrite,
        HostMethod::Download,
    ];
}

/// Content a page hands its host to copy or save: one media type, as text or as base64 bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostContent {
    /// The media type (`text/plain`, `image/png`, `application/json`).
    pub mime: String,
    /// The content as text, for a textual type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The content as standard base64, for a binary type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base64: Option<String>,
}

/// What became of a `download`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HostDownloadOutcome {
    /// The file was saved or handed to the system.
    Saved,
    /// The person dismissed the save panel or share sheet.
    Cancelled,
}

/// The kind of a wire message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HostMessageKind {
    /// Page → host.
    Request,
    /// Host → page, answering one request.
    Reply,
    /// Host → page, unsolicited.
    Event,
    /// Page → host: cancel one keyed daemon call.
    Cancel,
}

/// The color mode a host asks a page to follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum HostMode {
    /// Follow the system appearance.
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// Presentation the host asks the page to follow; the vocabulary of `@learnwy/presentation`. The
/// regional preferences are the person's choices, `system` included: a page resolves `system`
/// against its own platform, the same machine as the host's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostPresentation {
    /// The color mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<HostMode>,
    /// The palette id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
    /// The web language tag (`en`, `zh-CN`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The country, an ISO 3166-1 alpha-2 code, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// The time zone, an IANA id, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The currency, an ISO 4217 code, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// `metric`, `us`, `imperial`, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measurement: Option<String>,
    /// `celsius`, `fahrenheit`, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<String>,
    /// `h12`, `h23`, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hour_cycle: Option<String>,
    /// `monday`, `sunday`, `saturday`, or `system`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub week_start: Option<String>,
}

/// A daemon call from a page; the host attaches the extension's scoped token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostCallInit {
    /// The HTTP method; `GET` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Request headers; the host drops any `Authorization` the page sets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    /// The request body as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// The daemon's answer, flattened so it crosses any message channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostCallResult {
    /// The HTTP status.
    pub status: u16,
    /// Response headers, lower-case names.
    pub headers: BTreeMap<String, String>,
    /// The response body as text.
    pub body: String,
}

/// An event pushed by the host. For a known `type` (an `ExtensionEventType`), `data` is the
/// daemon's `ExtensionEvent`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostEvent {
    /// The event name (`store.changed`).
    #[serde(rename = "type")]
    pub kind: String,
    /// The event's payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl HostEvent {
    /// The event a host forwards for a daemon extension event of `kind`.
    pub fn forwarded(kind: ExtensionEventType, data: Value) -> Self {
        Self {
            kind: kind.as_str().to_owned(),
            data: Some(data),
        }
    }
}

/// Page → host: call `method` with positional `args`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostRequest {
    /// Always `lwy.host.v1`.
    #[serde(rename = "lwyHost")]
    pub lwy_host: String,
    /// Always `request`.
    pub kind: HostMessageKind,
    /// Chosen by the page, echoed by the reply.
    pub id: u64,
    /// Opaque document-local call identity; omitted by legacy pages/hosts.
    #[serde(rename = "callKey", default, skip_serializing_if = "Option::is_none")]
    pub call_key: Option<String>,
    /// The method.
    pub method: HostMethod,
    /// Positional arguments (see the module documentation).
    pub args: Vec<Value>,
}

/// Host → page: the outcome of one request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostReply {
    /// Always `lwy.host.v1`.
    #[serde(rename = "lwyHost")]
    pub lwy_host: String,
    /// Always `reply`.
    pub kind: HostMessageKind,
    /// The request's id.
    pub id: u64,
    /// Opaque document-local call identity; omitted by legacy pages/hosts.
    #[serde(rename = "callKey", default, skip_serializing_if = "Option::is_none")]
    pub call_key: Option<String>,
    /// Whether the method succeeded.
    pub ok: bool,
    /// The method's result when `ok`; absent for methods without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Why the method failed, when not `ok`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Host → page: an unsolicited event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostEventMessage {
    /// Always `lwy.host.v1`.
    #[serde(rename = "lwyHost")]
    pub lwy_host: String,
    /// Always `event`.
    pub kind: HostMessageKind,
    /// The event.
    pub event: HostEvent,
}

/// Page → host: cancel only the matching active daemon call in this document generation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HostCancel {
    /// Always `lwy.host.v1`.
    #[serde(rename = "lwyHost")]
    pub lwy_host: String,
    /// Always `cancel`.
    pub kind: HostMessageKind,
    /// The original request id (a positive safe integer in JavaScript).
    pub id: u64,
    /// The original call identity, at most 80 ASCII bytes; never an HTTP field.
    #[serde(rename = "callKey")]
    pub call_key: String,
}
