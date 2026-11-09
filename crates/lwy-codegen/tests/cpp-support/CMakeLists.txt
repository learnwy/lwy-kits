cmake_minimum_required(VERSION 3.20)
project(GeneratedCppConsumer LANGUAGES C CXX)
find_package(LwyGeneratedCpp 0.1.0 EXACT CONFIG REQUIRED)
add_executable(generated-cpp-consumer main.cpp)
set_target_properties(generated-cpp-consumer PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED YES CXX_EXTENSIONS NO)
target_compile_options(generated-cpp-consumer PRIVATE -Wall -Wextra -Wpedantic -Werror)
target_link_libraries(generated-cpp-consumer PRIVATE LwyGenerated::Cpp)
