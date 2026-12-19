# Ordinary generated C++ package check

This fixture exercises the generated `LwyGeneratedCpp 0.1.0` package and
`LwyGenerated::Cpp` target. It consumes the generated namespace and symbol names
returned by DESIGN. Each invocation takes a Bool from argv, creates its original
owner using APP, observes a budget failure on the caller's exhausted Work, and
clones using the caller's funded Work. After releasing the original and closing
the funded Work, it reads the retained Bool, releases it and checks owner cleanup
and allocator balance. The Rust fixture also checks deterministic emission,
origin spans, rejection and render control.

## Selected inputs

Use the reviewed `libs-app/native/cpp` bytes at
`e168336c021c244930abecc3607d3c662a7a767d`. The generated package locks
the full staged LwyAppCpp header, export, notice and archive payload by a
relocation-invariant digest. LwyAppCpp 0.1.0 requires these exact CONFIG packages
and probes their components during configure.

| Package | Version and components |
| --- | --- |
| LwyApp | 0.1.1, WorkV1 and TextWorkRecoveryV1 |
| LwyNumeric | 0.1.2, BoundedResourceV1, BoundedReceiptV1 and RangeNormalizeV1 |
| LwyNumericValue | 0.1.1, WorkV1 and RecoverableWorkV2 |
| LwyCodec | 0.1.1, WorkV1 and WorkRecoveryV1 |

Use the verified Normal Debug input directories and package receipts from
the accepted standalone APP consumer. The generated check reuses those
packages without rebuilding their producers.

Set `LwyAppCpp_DIR` to the explicit absolute package config directory. Both
generated entry points verify that payload before loading the exact version and
Core config. Configure in a scope where the six APP dependency targets have yet
to be imported so the verified config and its dependencies own the target
definitions.

## APP-owned staging recipe

After the four complete normal packages are bound, the APP owner can produce the
first private LwyAppCpp stage in the allocated window with this single-library
recipe. It uses the selected macOS SDK 27.0, AppleClang 21.0.0.21000334,
libc++ 220106 and libSystem 1359.0.0, with C++20, exceptions and RTTI off.
All prefix and build paths below are absolute and private. The supplied
CRT/triple labels are checked against the compiled APP profile in the consumer.
The actual runtime load commands and link inputs belong in the batch evidence.

```bash
cmake -S "$APP_SOURCE/native/cpp" -B "$APP_BUILD" \
  -DBUILD_TESTING=OFF -DCMAKE_BUILD_TYPE=Debug -DCMAKE_INSTALL_LIBDIR=lib \
  -DCMAKE_FIND_USE_PACKAGE_REGISTRY=OFF -DCMAKE_FIND_USE_SYSTEM_PACKAGE_REGISTRY=OFF \
  -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++ \
  "-DCMAKE_OSX_SYSROOT=$(xcrun --sdk macosx --show-sdk-path)" \
  -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET=27.0 \
  -DLWY_APP_CPP_TARGET_TRIPLE=arm64-apple-darwin27.0.0 -DLWY_APP_CPP_CRT=darwin-system \
  "-DLwyApp_DIR=$CORE/lib/cmake/LwyApp" \
  "-DLwyNumeric_DIR=$NUMERIC/lib/cmake/LwyNumeric" \
  "-DLwyNumericValue_DIR=$NUMERIC_VALUE/lib/cmake/LwyNumericValue" \
  "-DLwyCodec_DIR=$CODEC/lib/cmake/LwyCodec"
cmake --build "$APP_BUILD" --target lwy-app-cpp --parallel 1
cmake --install "$APP_BUILD" --prefix "$APP_CPP"
```

## Grouped DESIGN batch

Run from the physical DESIGN worktree using its existing Cargo target cache.
The first argument is a new private scratch path for only this fixture. The last
four arguments are the already relocated normal public dependencies. The script
stages the generated package with its selected APP C++ package, moves that stage
and configures the external consumer against the moved package.

```bash
bash crates/lwy-codegen/tests/cpp-support/run.sh \
  "$NEW_SCRATCH" "$APP_CPP" "$CORE" "$NUMERIC" "$NUMERIC_VALUE" "$CODEC"
```

Keep the selected dependency receipts and actual compiler/linker inputs with the
terminal exits. This batch witnesses one ordinary Bool clone in one named ABI
cell. Other scalars and shapes, nominal/recursive owners, projections, derives,
helpers, Range, codecs, callbacks, affine/native retirement and FFI, genuine
FRONT/LOWER bodies and registered runtime execution, and other toolchain/platform
cells require their own supported implementations and evidence.
