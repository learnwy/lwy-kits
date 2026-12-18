//! The offline extension cache layout (lwy arch/21, MVP 6): where a client keeps the static
//! bundles of offline features and the last registry the daemon served, so they open without a
//! daemon. Two writers share it, the Apple kit's `ExtensionCache` and lwy's installer that seeds
//! the Mac app's container, so the names are defined once here.
//!
//! Under the cache root ([`OFFLINE_CACHE_ROOT`], relative to the platform's application support
//! directory):
//!
//! - [`OFFLINE_CACHE_REGISTRY`] — the `/api/extensions` body as the daemon served it: a JSON
//!   array of [`crate::ExtensionEntry`].
//! - [`OFFLINE_CACHE_MENU`] — the `/api/menu` body as the daemon served it: a [`crate::Menu`].
//! - [`OFFLINE_CACHE_BUNDLES`]`/<hash>/` — one bundle per snapshot hash, shared by every feature
//!   that serves it; its files keep their snapshot paths.
//! - [`OFFLINE_CACHE_BUNDLES`]`/`[`OFFLINE_CACHE_STAGING_PREFIX`]`<hash>/` — a bundle being
//!   written (the prefix is `.staging-`, so the directory is `.staging-<hash>/`); it is renamed
//!   to its hash only when complete, so a reader never sees a partial copy.
//!
//! Any other directory under the root is a legacy per-feature copy (`<feature>/<hash>/`) that a
//! prune removes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The cache root, relative to the platform's application support directory.
pub const OFFLINE_CACHE_ROOT: &str = "lwy/extensions";
/// The directory under the root that holds every bundle by snapshot hash.
pub const OFFLINE_CACHE_BUNDLES: &str = "bundles";
/// The saved registry under the root.
pub const OFFLINE_CACHE_REGISTRY: &str = "registry.json";
/// The saved menu under the root: the `/api/menu` body as served, so an offline client shows
/// the same groups and order as the last online one.
pub const OFFLINE_CACHE_MENU: &str = "menu.json";
/// The name prefix of a bundle being written, inside the bundles directory.
pub const OFFLINE_CACHE_STAGING_PREFIX: &str = ".staging-";

/// The paths of one bundle, relative to the cache root, as every writer spells them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OfflineCachePaths {
    /// The complete bundle: `bundles/<hash>`.
    pub bundle: String,
    /// The bundle while it is written: `bundles/.staging-<hash>`.
    pub staging: String,
    /// The saved registry: `registry.json`.
    pub registry: String,
}

impl OfflineCachePaths {
    /// The paths for the bundle whose snapshot hash is `hash`.
    pub fn for_hash(hash: &str) -> Self {
        Self {
            bundle: format!("{OFFLINE_CACHE_BUNDLES}/{hash}"),
            staging: format!("{OFFLINE_CACHE_BUNDLES}/{OFFLINE_CACHE_STAGING_PREFIX}{hash}"),
            registry: OFFLINE_CACHE_REGISTRY.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_and_its_staging_copy_share_the_bundles_directory() {
        let paths = OfflineCachePaths::for_hash("3f2a");
        assert_eq!(paths.bundle, "bundles/3f2a");
        assert_eq!(paths.staging, "bundles/.staging-3f2a");
        assert_eq!(paths.registry, "registry.json");
    }
}
