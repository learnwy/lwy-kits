#[test]
fn ordinary_graph_exports_real_rust_package_and_symbol_consumer() {
    crate::rust_support::export::run();
}

#[test]
fn private_constructors_and_unavailable_requests_do_not_become_public_operations() {
    crate::rust_support::visibility::run();
}
