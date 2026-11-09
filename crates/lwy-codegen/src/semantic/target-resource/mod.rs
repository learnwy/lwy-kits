//! Closed request-bound resource, strict admission and owned resolution.
mod binding;
mod internal_hasher_reader;
mod request_identity;
pub use internal_hasher_reader::*;
pub(in crate::semantic) mod internal_hasher;
mod model;
mod codec_runtime;
pub(in crate::semantic) use codec_runtime::validate_codec_receipt_binding;
pub(in crate::semantic) use codec_runtime::validate_codec_runtime_descriptor;
pub(in crate::semantic) use codec_runtime::validate_codec_source_associations;
pub use codec_runtime::*;
mod shape;
pub use internal_hasher::{
    InternalHasherAdmissionContextV1, InternalHasherRepresentationApprovalV1,
    InternalHasherSupportInputsV1, InternalHasherSupportSelectionV1,
};
mod kernel;
mod kernel_scope;
#[cfg(test)]
mod kernel_sort_tests;
mod ordered_keys;
mod wire;
mod wire_compare;
#[cfg(test)]
mod wire_copy_tests;
#[cfg(test)]
mod wire_comparison_tests;
#[path = "wire-map.rs"]
mod wire_map;
#[cfg(test)]
mod wire_materialization_tests;
mod wire_materialize;
#[path = "wire-parse.rs"]
mod wire_parse;
#[path = "wire-read.rs"]
mod wire_read;
mod wire_record_sequence;
#[cfg(test)]
mod wire_record_sequence_tests;
#[path = "wire-resource.rs"]
mod wire_resource;
#[path = "wire-schema.rs"]
mod wire_schema;
mod wire_sequence;
#[path = "wire-shapes.rs"]
mod wire_shapes;
#[cfg(test)]
mod wire_size_tests;
#[path = "wire-stack.rs"]
mod wire_stack;
#[cfg(test)]
mod wire_static_field_tests;
#[path = "wire-write.rs"]
mod wire_write;
pub(in crate::semantic) use kernel_scope::with_independent_kernel;
mod artifacts;
#[path = "codec-shape.rs"]
mod codec_shape;
mod codecs;
#[path = "declaration-expressions.rs"]
mod declaration_expressions;
mod declarations;
mod definitions;
mod equivalence;
mod graph;
#[path = "helper-metadata.rs"]
mod helper_metadata;
mod helpers;
mod provenance;
#[path = "provenance-table.rs"]
mod provenance_table;
mod topology;
pub(in crate::semantic) use codecs::plan as plan_codec_projection_with_kernel_v1;
mod admit;
#[path = "artifact-source.rs"]
mod artifact_source;
mod assembly;
mod assembly_candidate;
pub use assembly_candidate::OwnedTargetTypesCandidateV1;
pub(in crate::semantic) use assembly_candidate::{BindingPlanOrigin, ComposedBindingArtifact};
mod output_storage;
pub(in crate::semantic) use output_storage::SharedTypeOutput;
use output_storage::TypeOutputStorage;
mod build;
mod companion;
#[cfg(test)]
#[path = "companion-polling-tests.rs"]
mod companion_polling_tests;
mod joins;
#[path = "key-index.rs"]
mod key_index;
mod ranges;
mod resolver;
#[path = "shape-map.rs"]
mod shape_map;
mod source;
mod work;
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

mod preparation_checks;
mod prepared_assembly;
mod prepared_view;
mod projection_admission;
pub use prepared_assembly::*;
pub(in crate::semantic) use prepared_view::prepare_target_type_view_with_work_v1;
pub(in crate::semantic) use prepared_view::{
    AdmittedProjectionSource, PreparedProjectionParts, PreparedProjectionSource,
};
pub use prepared_view::{
    PreparedTargetProjectionV1, PreparedTargetTypeInputsV1, PreparedTargetTypeViewV1,
};
pub use projection_admission::AdmittedTargetProjectionV1;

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
mod structural_checks;
mod structural_view;
#[cfg(test)]
mod structural_work;
pub(in crate::semantic) use checked_graph::CheckedTargetGraphV1;
#[cfg(test)]
pub(in crate::semantic) use structural_view::PreparedStructuralTargetTypeViewV1;
pub(in crate::semantic) use structural_view::prepare_structural_target_type_view_with_work_v1;
#[cfg(test)]
pub(in crate::semantic) use structural_work::StructuralTargetWorkV1;

#[cfg(test)]
mod structural_view_tests;
