#![allow(dead_code, unused_imports)]

use crate::support::*;
use lwy_codegen::semantic::symbol::ArtifactFile;
use lwy_codegen::semantic::{
    graph::*, render_control::*, request::*, target_resource::*, target_types::*, validate::*,
};
use std::cell::Cell;

mod confinement_tests;
mod fixture;
mod owner_tests;
mod wire_tests;

use fixture::HashFixture;
