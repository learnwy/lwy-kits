#![cfg(feature = "semantic-kotlin")]

mod kotlin_support;
mod support;

#[test]
fn renders_owned_sums_and_exports_an_external_kotlin_consumer() {
    kotlin_support::run();
}

#[test]
fn renders_authenticated_ranges_and_exports_a_jvm_consumer() {
    kotlin_support::range::run();
}
