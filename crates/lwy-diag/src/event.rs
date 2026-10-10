//! The event record: one line of a local event stream.

use serde::{Deserialize, Serialize};

/// One event: who (`source`) did what (`event_type`, `name`) and when (`ts`), with an opaque,
/// bounded JSON payload (`data`).
///
/// `S` is the host's source vocabulary. A strict enum makes decoding reject unknown sources; a
/// `String` accepts any. The record never interprets `data`: the host decides what may go into
/// it, and it must not carry raw user content, arguments, paths, or secrets.
///
/// Wire shape (one NDJSON line): `ts`, `source`, `type`, optional `name`, optional `data`, and
/// `private` only when true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event<S> {
    /// Unix epoch milliseconds as a decimal string (stable across machines, no integer-width
    /// ambiguity).
    pub ts: String,
    /// The producer, in the host's source vocabulary.
    pub source: S,
    /// The event type, chosen by the host (serialized as `type`).
    #[serde(rename = "type")]
    pub event_type: String,
    /// An optional bounded label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The opaque payload, transported as is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    /// A routing flag: the host keeps private events out of shared streams. Omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
}
