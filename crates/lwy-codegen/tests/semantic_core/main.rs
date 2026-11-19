//! Core semantic contract, codec, rejection, and C renderer integration tests.
//!
//! Shared request/graph fixtures live in `support`, and the C renderer's ABI fixtures
//! live in `c_support`. The render and C suites are sibling submodules so each folder
//! stays readable at a glance.
mod c_support;
mod support;

mod c;
mod render;
