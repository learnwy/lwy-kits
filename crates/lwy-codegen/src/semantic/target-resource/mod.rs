//! Closed request-bound resource, strict admission and owned resolution.
mod binding;
mod request_identity;
mod internal_hasher_reader;
pub use internal_hasher_reader::*;
mod shape;
mod model;
pub(in crate::semantic) mod internal_hasher;
pub use internal_hasher::{
    InternalHasherAdmissionContextV1, InternalHasherRepresentationApprovalV1,
    InternalHasherSupportInputsV1, InternalHasherSupportSelectionV1,
};
mod wire;
#[path = "wire-stack.rs"]
mod wire_stack;
#[path = "wire-write.rs"]
mod wire_write;
#[path = "wire-parse.rs"]
mod wire_parse;
#[path = "wire-read.rs"]
mod wire_read;
#[path = "wire-schema.rs"]
mod wire_schema;
#[path = "wire-shapes.rs"]
mod wire_shapes;
#[path = "wire-map.rs"]
mod wire_map;
#[path = "wire-resource.rs"]
mod wire_resource;
mod kernel;
mod kernel_scope;
pub(in crate::semantic) use kernel_scope::with_independent_kernel;
mod graph;
mod topology;
mod declarations;
#[path = "declaration-expressions.rs"]
mod declaration_expressions;
mod definitions;
mod equivalence;
mod provenance;
#[path = "provenance-table.rs"]
mod provenance_table;
mod artifacts;
mod helpers;
#[path = "helper-metadata.rs"]
mod helper_metadata;
#[path = "codec-shape.rs"]
mod codec_shape;
mod codecs;
pub(in crate::semantic) use codecs::plan as plan_codec_projection_with_kernel_v1;
mod ranges;
mod joins;
mod resolver;
mod admit;
mod source;
#[path = "shape-map.rs"]
mod shape_map;
mod build;
mod companion;
mod assembly;
mod work;
#[cfg(test)]
#[path = "companion-polling-tests.rs"]
mod companion_polling_tests;
#[path = "key-index.rs"]
mod key_index;
#[path = "artifact-source.rs"]
mod artifact_source;
pub use admit::{read_target_type_resource_v1, target_type_resource_v1};
pub use assembly::*;
pub use binding::*;
pub use build::*;
pub use companion::*;
pub use model::*;
pub use resolver::*;
pub use shape::*;
pub use source::*;
pub use work::*;

#[path = "closed-wire.rs"]
pub(in crate::semantic) mod closed_wire;

mod prepared_view;
mod preparation_checks;
mod prepared_assembly;
pub use prepared_assembly::*;
pub use prepared_view::PreparedTargetTypeViewV1;
pub(in crate::semantic) use prepared_view::prepare_target_type_view_with_work_v1;

#[cfg(test)]
mod preparation_test_support;
#[cfg(test)]
mod prepared_view_tests;

pub(in crate::semantic) use work::WorkIdentity;

mod legacy_assembly;

#[cfg(test)]
mod preparation_observer;

#[cfg(test)]
mod preparation_scan_observer;

mod checked_graph;
mod structural_view;
mod structural_checks;
mod structural_work;
pub(in crate::semantic) use checked_graph::CheckedTargetGraphV1;
pub(in crate::semantic) use structural_view::{
    PreparedStructuralTargetTypeViewV1, prepare_structural_target_type_view_with_work_v1,
};
pub(in crate::semantic) use structural_work::StructuralTargetWorkV1;

#[cfg(test)]
mod structural_view_tests;
