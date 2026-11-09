//! Ordinary C++20 library emission through the public APP C++ package.
mod driver;
mod emission;
mod emission_ir;
mod graph_model;
mod graph_operations;
mod graph_protocols;
mod graph_sums;
mod graph_bodies;
mod graph_schema;
mod declaration_spans;
mod projection;
mod graph_emission;
mod text;
mod storage;
mod scalar_views;
mod composition;
mod planning;
mod value_root;
mod helper_metadata;
mod helper_copy;
pub use helper_copy::copy_cpp_helper_contracts_with_charge_v1;
mod compiled_code;
pub use compiled_code::{
    CppCompiledCodeDefinitionV1, CppCompiledCodeSelectionV1, cpp_compiled_code_contract_v1,
};
mod ports;
pub use ports::CppValuePortV1;
mod operation_definition;
mod ordinary_table;
mod ordinary_inputs;
pub use ordinary_inputs::{CppOperationInputsV1, CppOrdinaryInputsV1};
mod type_factory;
pub use type_factory::{CppTypeFactoryDeclarationV1, CppTypeFactoryDefinitionV1};
mod type_table;
pub use ordinary_table::CppOrdinaryDefinitionTableV1;
pub use type_table::{CppTypeDeclarationsV1, CppTypeDefinitionTableV1};

pub use driver::{render_cpp_emission_with_work_v1, render_cpp_v1, render_cpp_with_control_v1};
pub use emission_ir::{CppArgumentsV1, CppOperationViewV1, CppResultV1, CppTargetEmissionV1};

pub use scalar_views::CppScalarViewV1;

pub use emission_ir::CppFamilyFactoryV1;
pub use planning::{
    CppRequiredFamilyFactoryV1, CppRequiredOperationV1, PreparedCppLibraryV1,
    prepare_cpp_library_with_work_v1,
};
pub use storage::CppStorageViewV1;
pub use value_root::{
    CppNativeBindingChoiceV1, CppNativeNumericPortV1, CppValueRootSelectionV1,
    cpp_value_root_contract_v1,
};

pub use operation_definition::{
    CppCloneDeclarationsV1, CppCloneDefinitionV1, CppOperationDeclarationsV1,
    CppOperationDefinitionV1, CppOrdinaryDeclarationsV1, CppOrdinaryDefinitionV1,
};

mod native_identity;
pub use native_identity::{
    CppNativeCallIdentityV1, copy_cpp_native_role_with_work_v1,
    copy_cpp_type_operation_with_work_v1, retain_cpp_native_call_identity_with_work_v1,
    same_cpp_type_operation_with_work_v1,
};
