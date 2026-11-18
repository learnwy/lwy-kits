//! Bounded original native call metadata retained by actual CPP emitter IR.
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    request::TypeEmissionRequest,
    target_binding_plan::{BindingOperationInputV1, ConcreteBindingKeyV1},
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1},
};
/// Retained complete original native identity, without runtime or binding authority.
pub struct CppNativeCallIdentityV1 {
    leaf: String,
    key: ConcreteBindingKeyV1,
}
impl CppNativeCallIdentityV1 {
    /// Canonical original catalogue leaf.
    pub fn leaf(&self) -> &str {
        &self.leaf
    }
    /// Original full concrete operation key, including ordered specialization arguments.
    pub fn key(&self) -> &ConcreteBindingKeyV1 {
        &self.key
    }
}
/// A metered metadata copy, without source, emitted-body, runtime or loader authority.
/// LANG keeps original checked provenance; actual writer records remain private.
pub fn retain_cpp_native_call_identity_with_work_v1(
    request: &TypeEmissionRequest,
    original: &BindingOperationInputV1<'_>,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CppNativeCallIdentityV1, SourceTypeRenderErrorV1> {
    work.with_wire(
        request,
        |k| {
            if original.leaf.is_empty() {
                return Err(TargetResourceReadErrorV1::MissingReference);
            }
            k.admit_items(original.leaf.len() as u64)?;
            let mut leaf = String::new();
            leaf.try_reserve_exact(original.leaf.len())
                .map_err(|_| TargetResourceReadErrorV1::Limit)?;
            leaf.push_str(original.leaf);
            Ok(CppNativeCallIdentityV1 {
                leaf,
                key: k.copy(original.key)?,
            })
        },
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )
}

/// Bounded compiler metadata copy; it does not certify any emitted declaration.
pub fn copy_cpp_native_role_with_work_v1(
    request: &TypeEmissionRequest,
    role: &crate::semantic::target_binding_plan::BindingRoleV1,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<crate::semantic::target_binding_plan::BindingRoleV1, SourceTypeRenderErrorV1> {
    work.with_wire(
        request,
        |k| k.copy(role),
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )
}

/// Bounded actual/expected operation metadata; no declaration/runtime certification.
pub fn copy_cpp_type_operation_with_work_v1(
    request: &TypeEmissionRequest,
    operation: &crate::semantic::target_types::TypeOperationV1,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<crate::semantic::target_types::TypeOperationV1, SourceTypeRenderErrorV1> {
    work.with_wire(
        request,
        |k| k.copy(operation),
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )
}
/// Compare complete logical operation metadata under the original request Work.
pub fn same_cpp_type_operation_with_work_v1(
    request: &TypeEmissionRequest,
    a: &crate::semantic::target_types::TypeOperationV1,
    b: &crate::semantic::target_types::TypeOperationV1,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    work.with_wire(
        request,
        |k| k.equal(a, b),
        crate::semantic::render::cpp::pipeline::driver::wire_error,
    )
}
