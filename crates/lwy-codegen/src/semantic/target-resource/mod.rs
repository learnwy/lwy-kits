//! Closed request-bound resource, strict admission and owned resolution.
mod binding;
mod request_identity;
pub use kernel::internal_hasher_reader::*;
pub(in crate::semantic) use kernel::internal_hasher;
mod model;
pub(in crate::semantic::target_resource) use model::{equivalence, key_index, ordered_keys, shape_map};
mod codec;
// `codec_shape` is reached only carrier-internally (`codec::codecs` -> `super::codec_shape`),
// so it is declared in the `codec` facade but not re-exported at this parent scope.
pub(in crate::semantic::target_resource) use codec::{codec_runtime, codecs, helper_metadata, helpers};
pub(in crate::semantic) use codec::codec_runtime::validate_codec_receipt_binding;
pub(in crate::semantic) use codec::codec_runtime::validate_codec_runtime_descriptor;
pub(in crate::semantic) use codec::codec_runtime::validate_codec_source_associations;
pub use codec::codec_runtime::*;
pub use kernel::internal_hasher::{
    InternalHasherAdmissionContextV1, InternalHasherRepresentationApprovalV1,
    InternalHasherSupportInputsV1, InternalHasherSupportSelectionV1,
};
mod kernel;
mod wire;
pub(in crate::semantic::target_resource) use wire::{wire_compare, wire_materialize};
pub(in crate::semantic) use wire::closed_wire;
pub(in crate::semantic::target_resource) use wire::codec::{
    wire_parse, wire_read, wire_stack, wire_write,
};
pub(in crate::semantic) use kernel::kernel_scope::with_independent_kernel;
mod artifacts;
#[path = "declaration-expressions.rs"]
mod declaration_expressions;
mod declarations;
mod definitions;
mod graph;
mod provenance;
#[path = "provenance-table.rs"]
mod provenance_table;
mod topology;
pub(in crate::semantic) use codec::codecs::plan as plan_codec_projection_with_kernel_v1;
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
mod ranges;
mod resolver;
mod source;
mod work;
pub use admit::{read_target_type_resource_v1, target_type_resource_v1};
pub use assembly::*;
pub use binding::*;
pub use build::*;
pub use companion::*;
pub use model::*;
pub use resolver::*;
pub use source::*;
pub use work::*;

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
