//! Local diagnostics and event streams with no product vocabulary.
//!
//! The host chooses the source vocabulary (`S`), the event types, the stream path, and the
//! clock; this crate owns the record shape, the sink contract, and the file mechanics.
//!
//! - `event`    -- `Event<S>`: one record with an opaque JSON payload
//! - `error`    -- `EventError`
//! - `sink`     -- `EventSink<S>` + `NdjsonSink<S>` (bounded rolling stream, atomic compaction,
//!   tail reads) + `NullSink`
//! - `snapshot` -- a bounded byte snapshot of a stream under the writer's shared lock

#![deny(missing_docs)]

mod error;
mod event;
mod sink;
mod snapshot;

pub use error::EventError;
pub use event::Event;
pub use sink::{EventSink, MAX_EVENT_STREAM_BYTES, NdjsonSink, NullSink};
pub use snapshot::{SnapshotError, read_locked_snapshot};
