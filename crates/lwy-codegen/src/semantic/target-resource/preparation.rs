//! Pre-emission preparation: checked views, projection admission and structural validation.
//!
//! This carrier owns the work that happens before any API or artifact is emitted:
//! supplied-metadata checks, the prepared target view and assembly bridge, projection
//! admission, and the ordinary structural route. Test-only observation probes live in
//! the gated `observer` subcarrier; the structural route is grouped under `structural`.
pub(in crate::semantic::target_resource) mod prepared_assembly;
pub(in crate::semantic::target_resource) mod prepared_view;
pub(in crate::semantic::target_resource) mod preparation_checks;
pub(in crate::semantic::target_resource) mod projection_admission;
pub(in crate::semantic::target_resource) mod structural;

#[cfg(test)]
pub(in crate::semantic::target_resource) mod prepared_view_tests;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod preparation_test_support;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod observer;

// Re-export the observer module names at carrier scope so in-group `super::` paths that
// named the probes before they were nested into the `observer` subcarrier keep resolving.
#[cfg(test)]
pub(in crate::semantic::target_resource) use observer::{
    preparation_observer, preparation_scan_observer,
};
