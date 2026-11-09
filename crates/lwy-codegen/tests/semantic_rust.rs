#![cfg(feature = "semantic-rust")]
mod support;
mod rust_support;

#[test]
fn ordinary_graph_exports_real_rust_package_and_symbol_consumer() {
    rust_support::export::run();
}

#[test]
fn private_constructors_and_unavailable_requests_do_not_become_public_operations() {
    rust_support::visibility::run();
}
