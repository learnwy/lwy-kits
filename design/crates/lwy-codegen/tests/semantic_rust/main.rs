#![cfg(feature = "semantic-rust")]

//! Rust package emission integration tests. `rust_support` holds the ordinary-package
//! fixtures and consumer templates, and `support` the generic request/graph fixtures.
mod support;

mod rust_support;
mod witness;
