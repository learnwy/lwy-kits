# Model an export that could short-circuit on the correct archive with an altered interface.
add_library(LwyApp::Cpp STATIC IMPORTED)
set_target_properties(LwyApp::Cpp PROPERTIES
    IMPORTED_CONFIGURATIONS DEBUG
    IMPORTED_LOCATION_DEBUG "${LwyAppCpp_DIR}/../../liblwy-app-cpp.a"
    INTERFACE_INCLUDE_DIRECTORIES "${CMAKE_CURRENT_LIST_DIR}"
    INTERFACE_LINK_LIBRARIES substituted-link-input)
