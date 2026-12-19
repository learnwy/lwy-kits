//! Shared binding-plan primitives: additive errors, call-local diagnostics,
//! concrete-key normalization, the reversible symbol allocator, and the finite
//! syntax-helper body, grouped to reduce the folder's direct file count.

pub(in crate::semantic::target_binding_plan) mod error;
pub(in crate::semantic::target_binding_plan) mod diagnostics;
pub(in crate::semantic::target_binding_plan) mod key;
pub(in crate::semantic::target_binding_plan) mod symbols;
pub(in crate::semantic::target_binding_plan) mod finite_helper;

pub use error::*;
pub use finite_helper::{
    FiniteSyntaxHelperInputsV1, FiniteSyntaxHelperV1, finite_syntax_helper_with_work_v1,
};
pub use key::encode_concrete_binding_key_with_work_v1;
pub use symbols::{
    BindingSymbolLocationV1, TargetBindingSymbolsV1, allocate_target_binding_symbols_with_work_v1,
};
