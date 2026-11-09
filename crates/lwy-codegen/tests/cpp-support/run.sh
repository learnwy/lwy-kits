#!/bin/bash
# Invoke only in the allocated offline, one-job verification batch.
set -euo pipefail
umask 077
if [ "$#" -ne 6 ]; then
    echo "usage: bash run.sh NEW_SCRATCH APP_CPP_PREFIX CORE_PREFIX NUMERIC_PREFIX NUMERIC_VALUE_PREFIX CODEC_PREFIX" >&2
    exit 2
fi
scratch=$1
app=$2
core=$3
numeric=$4
value=$5
codec=$6
for path in "$@"; do
    case "$path" in
        /*) ;;
        *) echo "expected an absolute path: $path" >&2; exit 2 ;;
    esac
done

check_package() {
    local prefix=$1 name=$2 archive=$3 header=$4
    local file
    for file in \
        "lib/cmake/$name/${name}Config.cmake" \
        "lib/cmake/$name/${name}ConfigVersion.cmake" \
        "lib/cmake/$name/${name}Targets.cmake" \
        "$archive" "$header"; do
        test -f "$prefix/$file" || { echo "missing $prefix/$file" >&2; return 1; }
    done
}
check_package "$app" LwyAppCpp lib/liblwy-app-cpp.a include/lwy/app/value.hpp
check_package "$core" LwyApp lib/liblwy-app-c.a include/lwy-app/text-work-recovery.h
check_package "$numeric" LwyNumeric lib/liblwy-numeric-c.a include/lwy-math/scalar.h
check_package "$value" LwyNumericValue lib/liblwy-numeric-value.a include/lwy-numeric/value-work-recovery.h
check_package "$codec" LwyCodec lib/liblwy-codec-c.a include/lwy-app/codec-work-recovery.h

app_digest=$(
    cd "$app"
    {
        find include/lwy/app -type f -name '*.hpp' -print
        find lib/cmake/LwyAppCpp -type f -name '*.cmake' -print
        find share/LwyAppCpp -type f -print
        printf '%s\n' lib/liblwy-app-cpp.a
    } | LC_ALL=C sort | while IFS= read -r file; do shasum -a 256 "$file"; done |
        shasum -a 256 | cut -d ' ' -f 1
)

design=$(cd "$(dirname "$0")/../../../.." && pwd -P)
mkdir -m 700 "$scratch"
sdk=$(xcrun --sdk macosx --show-sdk-path)
profile=(
    "-DCMAKE_OSX_SYSROOT=$sdk"
    -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET=27.0
    -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++
    -DCMAKE_BUILD_TYPE=Debug
    "-DCMAKE_CXX_FLAGS=-fno-fast-math -ffp-contract=off"
    -DCMAKE_FIND_USE_PACKAGE_REGISTRY=OFF -DCMAKE_FIND_USE_SYSTEM_PACKAGE_REGISTRY=OFF
)
deps=(
    "-DLwyApp_DIR=$core/lib/cmake/LwyApp"
    "-DLwyNumeric_DIR=$numeric/lib/cmake/LwyNumeric"
    "-DLwyNumericValue_DIR=$value/lib/cmake/LwyNumericValue"
    "-DLwyCodec_DIR=$codec/lib/cmake/LwyCodec"
)

(
    cd "$design"
    CPP_ORDINARY_EXPORT_DIR="$scratch" CPP_ORDINARY_APP_SHA256="$app_digest" \
        cargo test --locked --offline -j 1 -p lwy-codegen --no-default-features \
        --features semantic-cpp --test semantic_cpp -- --test-threads=1
)
cmake -S "$scratch/generated" -B "$scratch/generated-build" "${profile[@]}" "${deps[@]}" \
    "-DLwyAppCpp_DIR=$app/lib/cmake/LwyAppCpp" -DCMAKE_INSTALL_LIBDIR=lib
cmake --build "$scratch/generated-build" --parallel 1
mkdir "$scratch/stage"
cp -Rp "$app/." "$scratch/stage/"
cmake --install "$scratch/generated-build" --prefix "$scratch/stage"
mv "$scratch/stage" "$scratch/relocated"

cmake -S "$scratch/consumer" -B "$scratch/consumer-build" "${profile[@]}" "${deps[@]}" \
    "-DLwyAppCpp_DIR=$scratch/relocated/lib/cmake/LwyAppCpp" \
    "-DLwyGeneratedCpp_DIR=$scratch/relocated/lib/cmake/LwyGeneratedCpp"
cmake --build "$scratch/consumer-build" --parallel 1
"$scratch/consumer-build/generated-cpp-consumer" true
"$scratch/consumer-build/generated-cpp-consumer" false
