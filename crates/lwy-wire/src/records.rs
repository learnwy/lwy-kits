//! The records route's listing (`GET /api/records/{boundary}/{collection}`): the keys of one
//! record collection in a boundary's data plane, without document bodies.
//!
//! One record (`/api/records/{boundary}/{collection}/{key}`) is the page's own JSON document:
//! `GET` answers 200 with it or 404 (`not_found`) when the key is absent, `PUT` and `DELETE`
//! answer 204 (a delete of an absent key too), and every refusal is an [`crate::ErrorBody`]
//! (`conflict` for a boundary without a data plane, `forbidden` for one the active edition may
//! not reference, `payload_too_large` over the document limit).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One record of a collection: its key and file facts, never its content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RecordEntry {
    /// The record key (`[A-Za-z0-9._-]{1,64}`, not starting with `.`).
    pub key: String,
    /// The stored document's size in bytes.
    pub bytes: u64,
    /// Last modification as Unix milliseconds, when the file system reports one.
    pub modified_ms: Option<i64>,
}

/// `GET /api/records/{boundary}/{collection}`: the collection's records, sorted by key. A
/// collection that does not exist yet is empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RecordListing {
    /// The boundary the request named.
    pub boundary: String,
    /// The collection the request named.
    pub collection: String,
    /// The listed records, sorted by key.
    pub entries: Vec<RecordEntry>,
    /// The listing bound cut the collection short.
    pub truncated: bool,
}
