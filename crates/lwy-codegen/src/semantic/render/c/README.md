# C17 structural renderer API

`lwy_codegen::semantic::render::c::render_c` consumes `TypeEmissionRequest` and
`CRenderOptions`. `render_c_with_context` also accepts the existing trusted
`RenderValidationContext` for closed library declarations. Both return the existing
`RenderedTypes` envelope or `RenderRejected`; neither reads files, invokes a compiler,
loads installed packages, or publishes partial artifacts.

The legacy `Decl` / `Ty` APIs and TypeScript / Swift renderers are separate.

## Supply the native composition

Select `Dialect::C`, concrete graph nodes, exact source/package/module identities,
module mappings, origins, named codec requests, helper declarations and finite limits.
`CRenderOptions` supplies the exact native ABI, trusted `CHelperBinding` declarations,
private `CFactoryBinding` selections and a cancellation probe.

A helper binding selects a closed public header family. Its complete declaration
must equal the request declaration, including signatures, native ABI, algorithm/data
revisions and content identities. Generated callable requirements contain the symbols
actually used plus their exact transitive requirements. Native compilation and execution
remain necessary to qualify the selected package implementation. The renderer does not
infer an installed revision from a package name or a machine path.

The current native ABI guards cover little-endian 64-bit
`aarch64-apple-darwin`, `x86_64-apple-darwin`,
`aarch64-unknown-linux-gnu` and `x86_64-unknown-linux-gnu`.
Generated headers check byte size, pointer width, architecture, OS and helper ABIs.
Other native profile projections need an explicit target-owner implementation.

## Consume the returned artifacts

The result contains a header, C source and `lwy.c.module.v1` JSON metadata artifact.
Use `c_module_api(&rendered)` to obtain the actual registration entry, Value type
identities, the field-projection result type, codec storage/close entries and native input validators. Resolve value
operations through `TypeSymbol` and transparent names through `AliasSymbol`.
Do not reconstruct emitted names from source spelling or graph IDs.

C external operation names fit the C17 minimum significant identifier length. Full
request and trusted composition identities determine their namespace; every file has
its actual SHA-256 digest. Generated mappings identify module glue and its input
origins. Behavior expression/debug mappings remain LOWER's responsibility.

Register the module's ordinary schemas once in a caller-owned Value context before
constructing values. Ordinary schemas are the module's normal registered types,
whose values travel in opaque `lwy_value` handles; the Task/Resource/Stream/Scope
locator wrappers and affine Option/Result/Outcome layouts described below are
separate and excluded from these schemas. A module containing Json also takes its
caller-owned `lwy_json_env`; registration checks that it uses the same Value context. Serialize
context access on the host queue. Ordinary results own one Value handle; child inputs
are borrowed, accessor children are retained, and release delegates to Value's iterative
drain. Scalar byte views borrow storage until the retained input is released.

Constructors preserve ordered fields and payloads. Optional record fields take a
presence flag and the underlying value; the renderer creates one Presence layer.
Record accessors return explicit presence plus an owned underlying value. Union
accessor keys name the case. Their generated payload structs retain the declared public
field order, and failure leaves caller output untouched. A nonempty accessor output
must be released before reuse. Private constructors are not exported as public helpers.

Numeric constructors/views use `LwyNumeric::Value` sealed kind-specific ports. Duration
has its separate nominal frame tag and signed nanosecond constructor; *nominal* means
identity follows the declared definition and full specialization, not the underlying
integer shape or printed name. Numeric views
copy limbs into aligned caller arena storage; consume them before resetting the
caller's pre-view mark. Both Numeric and Value statuses are retained.
Bytes uses App's byte port; String and Scalar use the public text validator; Regex uses
the public compiled-program port and compiler. No numeric, text, regex or codec algorithm
is implemented here. Never has no constructor and admits no leaf payload.

Range uses the separate `NumericRange` family in `<lwy-numeric/range.h>`.
The constructor packs a caller-supplied `lwy_num_range`; the accessor returns an
independent native scalar copy. Both call the public ABI-1 pack/view entries and
preserve separate Numeric/Value statuses. Each of the eight fixed integer kinds has
its own sealed Range port. Create, reverse, count and index sequences through Numeric;
this renderer supplies no Range arithmetic or frame codec. Range remains separate from
scalar kind tags, supplies no Eq callback and adds no Hash/Ord/StateData/wire eligibility.

## Bind codecs and private factories

Each root has a caller-owned metadata bundle covering its finite requested identities.
A root is a top-level requested type, and the request's codec compositions are grouped
by its type identity. All requested codec compositions for one root form that root's
codec group: the renderer emits them as one bundle struct whose tag selects the
matching per-composition bundle. The root's `CodecSchema` entry opens a requested
composition index from the request's codec list. `CodecIdentity` returns that exact
identity. This C composition selector is not a source-language dynamic profile operation.

`Codec<T,P>` is an ordinary closed metadata value. Its constructor tag selects among
the requested identities with that exact compile-time profile. Its schema entry accepts
that value and opens only the associated metadata. It stores no native codec pointer
or hidden finalizer in ordinary Value bytes. Descriptor storage and a borrowed factory
registry must outlive the open codec; use the returned close entry explicitly.

Schema projection follows the validated root and paired graph/schema edges. It does
not infer TypeId associations from printed nominal names or numeric SchemaId ordering,
and does not repeat codec eligibility decisions.

A private factory selection is the trusted request-side choice of one module-owned
newtype conversion: the exact concrete nominal identity, authored conversion pair
and positive owner-assigned registry revision. The codegen writer turns that
selection into generated registry keys and glue; it does not author or own the
callbacks. Generated registry keys
retain the full defining package/content/module/specialization and function identities.
They are distinct from wire identity and schema version. Factory callbacks remain owned
by the defining module, must use the public work/cancellation port, borrow input and
publish one owned output only on success. Wire admission cannot replace their validation.

## Native declarations and ownership boundaries

Native exports use opaque Value ABI handles, status/out parameters and an explicit
opaque execution context owned by LOWER/composition. Generated input validators check
exact types without consuming inputs. LOWER supplies behavior bodies, context lifecycle,
owned-parameter transfer and Fault handling; no unwind or longjmp may cross the entry.

Task, Resource, Stream and Scope have distinct native locator/guard wrappers. Affine
Option/Result/Outcome use explicit nested tagged storage. They are excluded from ordinary
Value schemas and clone/release helpers. Guarded slot movement and asynchronous invocation
remain the runtime/LOWER owner's responsibility.

Contextual effectful/affine/async callable invocation, Grant/Borrow
token projection, and the five closed library opaque layouts retain public owner joins.
Their current MissingHelper regressions expose unfinished selected obligations; they do
not qualify those types as supported or remove them from the full renderer outcome.

## Run the synthetic public consumers

Produce a fresh caller-owned output directory from the repository:

```sh
cargo run -p lwy-codegen --example semantic-c -- /absolute/output/generated-c
cmake -S /absolute/output/generated-c -B /absolute/output/build \
  -DCMAKE_PREFIX_PATH="$C_PREFIX" -DCMAKE_BUILD_TYPE=Debug
cmake --build /absolute/output/build
ctest --test-dir /absolute/output/build --output-on-failure
```

When composing the Range-capable NumericValue package with a separately installed
Codec package, use fresh build directories and select `LwyApp_DIR`, `LwyNumeric_DIR`,
`LwyNumericValue_DIR` and `LwyCodec_DIR` explicitly. The first three must resolve to the
same configuration of the Range-capable package set. Codec must use the matching normal
or sanitized configuration. Read the generated build-local `imports.txt` to verify actual
archive locations; a cached package version alone does not establish the selection.

Repeat with a separate build directory, the matching sanitized public prefix and
`-DCONSUMER_SANITIZERS=ON`. Run the generated `pure-bytes` and `pure-numeric`
subdirectories the same way. They link only `LwyApp::C` or `LwyNumeric::Value`,
respectively. The `pure-range` consumer also links only `LwyNumeric::Value` and exercises
all eight Range kinds, containers, escaping snapshots, malformed leaves and failures. The broad consumer imports exact CMake packages for App, NumericValue
and Codec. Missing prefixes, packages or a real C17 compiler fail explicitly.
The producer and consumers use synthetic public graph inputs and independent expected
values; they do not certify source lowering, a whole C backend or six-target L1 support.
