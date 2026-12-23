//! Closed request-bound resource, strict admission and owned resolution.
pub use kernel::internal_hasher_reader::*;
mod model;
mod codec;
// `codec_shape` is reached only carrier-internally (`codec::codecs` -> `super::codec_shape`),
// so it is declared in the `codec` facade but not re-exported at this parent scope.
pub(in crate::semantic) use codec::codec_runtime::validate_codec_receipt_binding;
pub(in crate::semantic) use codec::codec_runtime::validate_codec_runtime_descriptor;
pub(in crate::semantic) use codec::codec_runtime::validate_codec_source_associations;
pub use codec::codec_runtime::*;
pub use kernel::internal_hasher::{
    InternalHasherAdmissionContextV1, InternalHasherRepresentationApprovalV1,
    InternalHasherSupportInputsV1, InternalHasherSupportSelectionV1,
};
pub(in crate::semantic) mod kernel;
pub(in crate::semantic) mod wire;
pub(in crate::semantic) use kernel::kernel_scope::with_independent_kernel;
mod graph;
pub(in crate::semantic) use codec::codecs::plan as plan_codec_projection_with_kernel_v1;
mod assembly;
pub use assembly::admission::admit::{read_target_type_resource_v1, target_type_resource_v1};
pub use assembly::admission::binding::*;
pub use assembly::admission::companion::*;
pub use assembly::admission::resolver::*;
pub use assembly::admission::source::*;
pub use assembly::admission::work::*;
pub(in crate::semantic) use assembly::assembly_candidate::BindingPlanOrigin;
#[cfg(feature = "semantic-cpp")]
pub(in crate::semantic) use assembly::assembly_candidate::ComposedBindingArtifact;
pub use assembly::assembly_candidate::OwnedTargetTypesCandidateV1;
pub(in crate::semantic) use assembly::output_storage::SharedTypeOutput;
use assembly::output_storage::TypeOutputStorage;
pub use assembly::*;
pub use build::*;
pub use model::*;

mod preparation;
pub use preparation::prepared_assembly::*;
#[cfg(feature = "semantic-cpp")]
pub(in crate::semantic) use preparation::prepared_view::PreparedProjectionParts;
pub(in crate::semantic) use preparation::prepared_view::prepare_target_type_view_with_work_v1;
pub(in crate::semantic) use preparation::prepared_view::{
    AdmittedProjectionSource, PreparedProjectionSource,
};
pub use preparation::prepared_view::{
    PreparedTargetProjectionV1, PreparedTargetTypeInputsV1, PreparedTargetTypeViewV1,
};
pub use preparation::projection_admission::AdmittedTargetProjectionV1;

pub(in crate::semantic) use assembly::admission::work::WorkIdentity;

pub(in crate::semantic) use graph::checked_graph::CheckedTargetGraphV1;
#[cfg(test)]
pub(in crate::semantic) use preparation::structural::structural_view::PreparedStructuralTargetTypeViewV1;
#[cfg(any(
    test,
    feature = "semantic-cpp",
    feature = "semantic-kotlin",
    feature = "semantic-rust",
    feature = "semantic-swift"
))]
pub(in crate::semantic) use preparation::structural::structural_view::prepare_structural_target_type_view_with_work_v1;
#[cfg(test)]
pub(in crate::semantic) use preparation::structural::structural_work::StructuralTargetWorkV1;
