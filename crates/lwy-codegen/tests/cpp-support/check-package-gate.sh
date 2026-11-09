#!/bin/bash
# Targeted configure checks. Reuse the previously verified archive and headers.
set -euo pipefail
umask 077
if [ "$#" -ne 7 ]; then
    echo "usage: bash check-package-gate.sh NEW_SCRATCH PRIOR_RELOCATED APP_CPP CORE NUMERIC NUMERIC_VALUE CODEC" >&2
    exit 2
fi
scratch=$1
prior=$2
app=$3
core=$4
numeric=$5
value=$6
codec=$7
fixture=$(cd "$(dirname "$0")" && pwd -P)
design=$(cd "$fixture/../../../.." && pwd -P)
mkdir -m 700 "$scratch"
trap 'printf "terminal %s\n" "$?"' EXIT
step() {
    local label=$1
    shift
    local rc=0
    "$@" > "$scratch/$label.log" 2>&1 || rc=$?
    printf '%s %s\n' "$label" "$rc"
    return "$rc"
}

app_digest=$(
    cd "$app" || exit 1
    {
        find include/lwy/app -type f -name '*.hpp' -print
        find lib/cmake/LwyAppCpp -type f -name '*.cmake' -print
        find share/LwyAppCpp -type f -print
        printf '%s\n' lib/liblwy-app-cpp.a
    } | LC_ALL=C sort | while IFS= read -r file; do shasum -a 256 "$file"; done |
        shasum -a 256 | cut -d ' ' -f 1
)
cd "$design"
step emit env CPP_ORDINARY_EXPORT_DIR="$scratch" CPP_ORDINARY_APP_SHA256="$app_digest" \
    cargo test --locked --offline -j 1 -p lwy-codegen --no-default-features \
    --features semantic-cpp --test semantic_cpp -- --test-threads=1

profile=(
    "-DCMAKE_OSX_SYSROOT=$(xcrun --sdk macosx --show-sdk-path)"
    -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET=27.0
    -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++
    -DCMAKE_BUILD_TYPE=Debug "-DCMAKE_CXX_FLAGS=-fno-fast-math -ffp-contract=off"
    -DCMAKE_FIND_USE_PACKAGE_REGISTRY=OFF -DCMAKE_FIND_USE_SYSTEM_PACKAGE_REGISTRY=OFF
    "-DLwyApp_DIR=$core/lib/cmake/LwyApp"
    "-DLwyNumeric_DIR=$numeric/lib/cmake/LwyNumeric"
    "-DLwyNumericValue_DIR=$value/lib/cmake/LwyNumericValue"
    "-DLwyCodec_DIR=$codec/lib/cmake/LwyCodec"
)

expect_rejection() {
    local label=$1 diagnostic=$2 rc=0
    shift 2
    step "$label" "$@" || rc=$?
    test "$rc" -eq 1
    grep -Fq "$diagnostic" "$scratch/$label.log"
}

cp -Rp "$app" "$scratch/poison"
poison_dir=$scratch/poison/lib/cmake/LwyAppCpp
printf 'file(WRITE "%s" "executed")\n' "$scratch/poison-executed" > "$poison_dir/LwyAppCppConfig.cmake"
expect_rejection build-poison 'payload differs from the selected content' \
    cmake -S "$scratch/generated" -B "$scratch/build-poison" "${profile[@]}" "-DLwyAppCpp_DIR=$poison_dir"
test ! -e "$scratch/poison-executed"

step build-configure cmake -S "$scratch/generated" -B "$scratch/build" "${profile[@]}" \
    "-DLwyAppCpp_DIR=$app/lib/cmake/LwyAppCpp" -DCMAKE_INSTALL_LIBDIR=lib
cp -Rp "$prior" "$scratch/relocated"
installed=$scratch/relocated/lib/cmake/LwyGeneratedCpp
cp "$scratch/build/LwyGeneratedCppConfig.cmake" "$installed/"
cp "$scratch/generated/cmake/SelectedApp.cmake" "$installed/"
consumer=(cmake -S "$scratch/consumer" "${profile[@]}" "-DLwyGeneratedCpp_DIR=$installed")
expect_rejection installed-poison 'payload differs from the selected content' \
    "${consumer[@]}" -B "$scratch/installed-poison" "-DLwyAppCpp_DIR=$poison_dir"
test ! -e "$scratch/poison-executed"
relocated_app=$scratch/relocated/lib/cmake/LwyAppCpp
expect_rejection preexisting-target 'Pre-existing APP dependency target: LwyApp::Cpp' \
    "${consumer[@]}" -B "$scratch/preexisting-target" "-DLwyAppCpp_DIR=$relocated_app" \
    "-DCMAKE_PROJECT_INCLUDE=$fixture/preexisting-app.cmake"
step installed-configure "${consumer[@]}" -B "$scratch/consumer-build" "-DLwyAppCpp_DIR=$relocated_app"
