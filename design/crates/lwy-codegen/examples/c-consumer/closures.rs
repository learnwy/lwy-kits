use crate::{c_support, support};
use lwy_codegen::semantic::{graph::*, render::c::*, symbol::*};
use std::{error::Error, fs};

pub fn emit(output: &std::path::Path) -> Result<(), Box<dyn Error>> {
    for (name, kind, package, target) in [
        ("pure-bytes", ScalarKind::Bytes, "LwyApp", "LwyApp::C"),
        (
            "pure-numeric",
            ScalarKind::UInt64,
            "LwyNumericValue",
            "LwyNumeric::Value",
        ),
    ] {
        let r = c_support::admitted(support::request(
            vec![support::node(1, TypeShape::Scalar(kind))],
            1,
        ));
        let rendered = render_c(&r, &c_support::options())?;
        let api = c_module_api(&rendered)?;
        let directory = output.join(name);
        fs::create_dir_all(&directory)?;
        for file in &rendered.files {
            fs::write(directory.join(&file.path), &file.bytes)?;
        }
        let symbol = |role| {
            rendered
                .symbols
                .iter()
                .find(|s| s.key.ty == TypeId(1) && s.key.role == role)
                .unwrap()
                .target
                .name
                .clone()
        };
        let make = symbol(SymbolRole::Constructor);
        let view = symbol(SymbolRole::Accessor);
        let release = symbol(SymbolRole::Release);
        let body = if kind == ScalarKind::Bytes {
            format!(
                "const unsigned char raw[]={{0xff,0,0xfe}};lwy_value_result result={make}(opened.context,raw,sizeof raw);assert(result.status==LWY_VALUE_OK);const void *bytes=NULL;size_t size=0;assert({view}(opened.context,result.value,&bytes,&size)==LWY_VALUE_OK && size==3 && memcmp(bytes,raw,3)==0);lwy_value_result rejected={make}(opened.context,raw,sizeof raw);assert(rejected.status==LWY_VALUE_CAPACITY && rejected.value.owner==0);assert({release}(opened.context,&result.value)==LWY_VALUE_OK);"
            )
        } else {
            format!(
                "alignas(max_align_t) static unsigned char memory[1048576];lwy_num_arena numbers;assert(lwy_num_arena_init(&numbers,memory,sizeof memory,1024,65536,LWY_NUMERIC_STACK_BYTES,1000000)==LWY_NUM_OK);lwy_value value={{0}};lwy_numeric_value_status s={make}(opened.context,&numbers,(lwy_num_value){{.kind=LWY_NUM_U64,.value.bits=UINT64_MAX}},&value);assert(s.numeric==LWY_NUM_OK && s.value==LWY_VALUE_OK);lwy_num_value native; s={view}(opened.context,&numbers,value,&native);assert(s.numeric==LWY_NUM_OK && s.value==LWY_VALUE_OK && native.kind==LWY_NUM_U64 && native.value.bits==UINT64_MAX);assert({release}(opened.context,&value)==LWY_VALUE_OK);"
            )
        };
        let fixture = include_str!("../../tests/semantic_core/c_support/closure.c")
            .replace("@HEADER@", &api.header)
            .replace("@REGISTER@", api.registration.as_ref().unwrap())
            .replace("@BODY@", &body);
        fs::write(directory.join("consumer.c"), fixture)?;
        let source = &rendered
            .files
            .iter()
            .find(|f| f.kind == ArtifactKind::TargetSource)
            .unwrap()
            .path;
        let cmake = format!(
            "cmake_minimum_required(VERSION 3.20)\nproject(lwy_generated_closure LANGUAGES C)\nfind_package({package} 0.1.0 EXACT CONFIG REQUIRED)\nadd_executable(consumer consumer.c {source})\nset_target_properties(consumer PROPERTIES C_STANDARD 17 C_STANDARD_REQUIRED YES C_EXTENSIONS NO)\ntarget_compile_options(consumer PRIVATE -Wall -Wextra -Werror)\ntarget_link_libraries(consumer PRIVATE {target})\nfile(GENERATE OUTPUT \"${{CMAKE_BINARY_DIR}}/imports.txt\" CONTENT \"{target}=$<TARGET_FILE:{target}>\\n\")\noption(CONSUMER_SANITIZERS \"Use matching sanitized prefix\" OFF)\nif(CONSUMER_SANITIZERS)\n target_compile_options(consumer PRIVATE -fsanitize=address,undefined -fno-omit-frame-pointer)\n target_link_options(consumer PRIVATE -fsanitize=address,undefined)\nendif()\nenable_testing()\nadd_test(NAME generated_closure COMMAND consumer)\n"
        );
        fs::write(directory.join("CMakeLists.txt"), cmake)?;
    }
    Ok(())
}
