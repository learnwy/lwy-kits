//! Structural authority fixtures; these never claim genuine Source or engine membership.
#[path = "target-resource-support/mod.rs"]
mod support;
use lwy_codegen::semantic::symbol::ArtifactFile;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*, validate::*,
};
use std::cell::Cell;
use support::*;

#[path = "internal_hasher/fixture.rs"]
mod fixture;
use fixture::HashFixture;
#[path = "internal_hasher/wire_tests.rs"]
mod wire_tests;
#[path = "internal_hasher/confinement_tests.rs"]
mod confinement_tests;
#[path = "internal_hasher/owner_tests.rs"]
mod owner_tests;
