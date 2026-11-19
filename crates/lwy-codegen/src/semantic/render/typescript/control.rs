//! TypeScript control/role/signature intermediate representation, grouped to
//! reduce the renderer folder's direct file count.

#[cfg(test)]
pub(in crate::semantic::render::typescript) mod control_ir;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod control_text;
// Remove once Range emission consumes the attached binding and integer domain under original Work.
#[expect(
    dead_code,
    reason = "Retain the deferred Range planner and exact integer and factory facts."
)]
pub(in crate::semantic::render::typescript) mod range_ir;
#[cfg(test)]
pub(in crate::semantic::render::typescript) mod actual_control;
pub(in crate::semantic::render::typescript) mod role_ir;
pub(in crate::semantic::render::typescript) mod role_text;
pub(in crate::semantic::render::typescript) mod actual_role;
pub(in crate::semantic::render::typescript) mod actual_signature;
