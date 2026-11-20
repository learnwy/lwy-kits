//! Ordinary C++20 library emission through the public APP C++ package.
//!
//! Split into five cohesive sub-facades to stay within the source-file cap. The public item
//! surface previously re-exported from this flat module is preserved verbatim by pointing each
//! re-export at the module's new sub-facade location; leaf modules stay private to `cpp`.

mod contract;
mod definition;
mod graph;
mod pipeline;
mod writing;

pub use contract::helper_copy::copy_cpp_helper_contracts_with_charge_v1;
pub use definition::compiled_code::{
    CppCompiledCodeDefinitionV1, CppCompiledCodeSelectionV1, cpp_compiled_code_contract_v1,
};
pub use definition::ordinary_inputs::{CppOperationInputsV1, CppOrdinaryInputsV1};
pub use definition::ordinary_table::CppOrdinaryDefinitionTableV1;
pub use definition::type_factory::{CppTypeFactoryDeclarationV1, CppTypeFactoryDefinitionV1};
pub use definition::type_table::{CppTypeDeclarationsV1, CppTypeDefinitionTableV1};
pub use graph::ports::CppValuePortV1;

pub use pipeline::driver::{
    render_cpp_emission_with_work_v1, render_cpp_v1, render_cpp_with_control_v1,
};
pub use pipeline::emission_ir::{
    CppArgumentsV1, CppFamilyFactoryV1, CppOperationViewV1, CppResultV1, CppTargetEmissionV1,
};

pub use writing::scalar_views::CppScalarViewV1;

pub use contract::value_root::{
    CppNativeBindingChoiceV1, CppNativeNumericPortV1, CppValueRootSelectionV1,
    cpp_value_root_contract_v1,
};
pub use pipeline::planning::{
    CppRequiredFamilyFactoryV1, CppRequiredOperationV1, PreparedCppLibraryV1,
    prepare_cpp_library_with_work_v1,
};
pub use pipeline::storage::CppStorageViewV1;

pub use definition::operation_definition::{
    CppCloneDeclarationsV1, CppCloneDefinitionV1, CppOperationDeclarationsV1,
    CppOperationDefinitionV1, CppOrdinaryDeclarationsV1, CppOrdinaryDefinitionV1,
};

pub use contract::native_identity::{
    CppNativeCallIdentityV1, copy_cpp_native_role_with_work_v1,
    copy_cpp_type_operation_with_work_v1, retain_cpp_native_call_identity_with_work_v1,
    same_cpp_type_operation_with_work_v1,
};
