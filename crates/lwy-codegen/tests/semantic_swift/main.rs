#![cfg(feature = "semantic-swift")]

//! Swift emission integration tests. `support` holds the structural target-resource fixtures
//! and `fixture`/`nominal`/`changed` the ordinary nominal-graph producers and witnesses. The
//! shared render-control `Probe` and artifact `Bundle` live at the crate root so every witness
//! module reaches them through `super`.
mod support;

mod changed;
mod fixture;
mod nominal;
mod witness;

use crate::fixture::*;
use lwy_codegen::semantic::{
    graph::*, render::swift::*, render_control::*, request::*, symbol::*, target_resource::*,
    target_types::*,
};

struct Probe(RenderControlStateV1);
impl RenderControlProbeV1 for Probe {
    fn poll(&self) -> RenderControlStateV1 {
        self.0
    }
}

struct Bundle<'a>(&'a [ArtifactFile]);
impl TargetArtifactBytesV1 for Bundle<'_> {
    fn get(&self, path: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.as_slice())
    }
}
