//! Target binding-plan admission, identity, role, syntax, and bound-preparation tests.
//!
//! `baseline` holds the structural target-resource fixtures, `fixture` the binding-plan
//! producers, and `support` the generic request/graph fixtures. The `plan_fixture`,
//! `syntax_fixture`, and `frame_fixture` aliases surface individual producer modules at the
//! crate root the way the former standalone test binaries declared them.
mod baseline;
mod bound_preparation;
mod fixture;
mod frame_fixture;
mod plan_fixture;
mod support;
mod syntax_fixture;

mod cases;
