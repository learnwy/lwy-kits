//! The extension subsystem: the live extension model and the offline cache a
//! client keeps for it. Grouped to keep the crate root within the folder-size
//! cap; re-exported at the crate root so the public module paths are unchanged.

pub mod extensions;
pub mod offline_cache;
