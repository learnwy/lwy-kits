# Kotlin/JVM17 ordinary consumer

The integration test drives the public `render_kotlin_v1` with
`Option<Presence<Nullable<String>>>` and a UInt64 declaration. The Kotlin fixture gets its
imports and operation names from the returned public indexes. It passes command-line text
through APP UTF-16 admission and the generated constructors, releases the original roots,
then observes an independently retained byte-exact payload. It also exercises None, Absent
and Present(Null). The expanded fixture traverses
`Outcome<Result<Tuple2<List<String>, Bool>, String>, String>`, covers both Result cases
and all six Outcome cases, and checks fixed-array clone and fallible indexing. The keyed
fixture tests byte-distinct Unicode keys, insertion order, immutable update/removal,
duplicate Set insertion, retained projection, and rejection after Store close. An aggregate
key fixture uses independently built `Tuple2<List<String>, Bool>` keys and `String`
values. Its graph contains both key and value Options and checks the generated lookup
returns the owned value Option. The actual
APP Store must drain before close.

## One offline batch

Run from the physical DESIGN worktree after the heavy lane is allocated. Use the existing
Cargo target and selected Rust toolchain with its matching compiler and rustdoc. Supply the exact staged
APP Core JAR and SHA-256 from the owned Map lookup producer as
`KOTLIN_CORE_JAR` and `KOTLIN_CORE_SHA256`. Earlier Kotlin witness JARs lack the joined collection construction and owned Map lookup ports. All generated artifacts
and JARs go in private fixture scratch.

```bash
set -euo pipefail
umask 077
export JAVA_HOME="$HOME/.local/share/mise/installs/java/17.0.2"
KOTLIN="$HOME/.local/share/mise/installs/kotlin/2.3.10/kotlinc"
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/semantic-kotlin-jvm17.XXXXXXXX")"

CORE="$STAGE/lwy-app-core-0.1.0.jar"
cp "${KOTLIN_CORE_JAR:?set the staged collection-construction Core JAR}" "$CORE"
CORE_HASH="$(shasum -a 256 "$CORE" | cut -d ' ' -f 1)"
test "$CORE_HASH" = "${KOTLIN_CORE_SHA256:?set the producer JAR digest}"

KOTLIN_ORDINARY_EXPORT_DIR="$STAGE" KOTLIN_ORDINARY_CORE_SHA256="$CORE_HASH" \
    CARGO_BUILD_JOBS=1 \
    cargo test --offline --locked -j 1 -p lwy-codegen --no-default-features \
        --features semantic-kotlin --test semantic_kotlin -- --test-threads=1

FLAGS=(-language-version 2.3 -api-version 2.3 -jvm-target 17 -Xjdk-release=17
       -Xbackend-threads=1 -Xexplicit-api=strict -Werror -no-reflect -jdk-home "$JAVA_HOME")
LIBRARY="$STAGE/generated.jar"
"$KOTLIN/bin/kotlinc" "${FLAGS[@]}" -module-name semantic_generated -classpath "$CORE" \
    -d "$LIBRARY" "$STAGE/generated/src/main/kotlin"
"$KOTLIN/bin/kotlinc" "${FLAGS[@]}" -module-name semantic_external_consumer \
    -classpath "$LIBRARY:$CORE" -d "$STAGE/consumer.jar" "$STAGE/consumer/src/main/kotlin"
"$JAVA_HOME/bin/java" -cp "$STAGE/consumer.jar:$LIBRARY:$CORE:$KOTLIN/lib/kotlin-stdlib.jar" \
    consumer.MainKt 'é and 🧭'
```

The CLI run exercises distinct library and consumer modules. Gradle package verification
additionally needs Gradle 9.0.0 and the cached KGP 2.3.10 and Kotlin 2.3.10 dependency
closure. Once those exact inputs exist, use the staged settings and run these steps with
the same JDK and Core JAR.

```bash
"$GRADLE_9_0_0" --offline --no-daemon --max-workers=1 -p "$STAGE/generated" \
    -Porg.gradle.java.installations.paths="$JAVA_HOME" -PlwyAppCoreJar="$CORE" jar sourcesJar
cp "$STAGE/generated/build/libs/generated-fixture-0.1.0.jar" "$STAGE/relocated-generated.jar"
"$GRADLE_9_0_0" --offline --no-daemon --max-workers=1 -p "$STAGE/consumer" \
    -Porg.gradle.java.installations.paths="$JAVA_HOME" -PlwyAppCoreJar="$CORE" \
    -PgeneratedJar="$STAGE/relocated-generated.jar" run --args='"é and 🧭"'
```

## Remaining contract cells

- R01 covers the admitted Kotlin/JVM17 ordinary subset. R02–04 require Range and source-control
  entry composition. R05–10 need bound-plan/resource integration, including exact symbol spans,
  helper joins and frames. The frozen structural `SymbolKey` cannot key builtin sum cases.
  The ordinary API index records empty-case symbols via `CaseMake`.
- Scalars have target representations except Regex. Fixed-width integer, float, Duration,
  BigInt, Decimal and Json payloads inside sums still need exact typed APP witnesses or
  representation adapters. The APP integer witness yields `LInteger`, which cannot
  witness a Kotlin primitive. Remaining scalar arithmetic, conversion, parsing, formatting,
  String/Bytes/Unicode, Regex and JSON operations need their selected public bindings.
- Option, Presence, Nullable, Result and ordinary Outcome use original APP owners and
  observation sums. Tuple2 uses APP make and both projections. List uses APP empty construction,
  immutable append and indexed projection. A fixed array has a private length-specific wrapper,
  explicit constructor operands (0–16), and APP-backed clone/release/index. Generated indexing
  uses a UInt64 graph node when one is supplied and retains APP's `Call<Verdict<…>>` channels.
- A generated array wrapper cannot be nested in a witnessed APP aggregate yet. APP's closed
  `ValueWitness.array` witnesses `LArray<T>`, whose Kotlin type does not carry the const length.
  Wider array construction needs a typed bulk ingress. Other tuple arities, collection
  transforms/traversal/callbacks, Range, nominal records/enums/unions/newtypes, recursion and
  transparent aliases remain open. APP exposes no public arbitrary nominal Store witness.
- Ordinary Map and Set admit closed scalar APP Eq/Hash witnesses for Bool, Unit, Scalar,
  String and Bytes, plus recursively supported List, Tuple2 and ordinary sum keys
  (Option, Nullable, Presence, Result and Outcome). The host selects the seed when opening its Store and
  passes only `CollectionConstruction` to the generated Make entry. Indexed operations
  cover put/insert, removal, membership (when Bool is present), and insertion-order indexing
  (when UInt64 is present). When the graph includes the matching `Option<V>`, the generated
  Map `get` calls APP `getOwned` and returns `Call<LOwnedOption<V>>` from the original Store.
  The fixture checks both cases and reads the Some payload after releasing its Option.
  Fixed-array wrappers, Map/Set as keys, arbitrary nominal keys and custom/private Hash
  remain outside this lane. Derives, callback traversal and codec bindings remain open.
- R11–16 need a Kotlin body and factory producer linked to the accepted declarations and
  selected APP binder. Callable, affine, async, service, resource, stream, token and opaque
  runtime support still need typed frames, capture/offer, Source ingress and runtime
  retirement joins. The generated ordinary subset uses the public Store as its construction
  context and carries no Source authority.
- The emitted recipe specifies a local library JAR and source JAR with a digest-checked Core
  JAR input. Published Maven/Gradle metadata, official wrapper and dependency verification
  closure, JAR inspection and normal external Gradle execution remain open.
- JNI still needs local/global reference ownership, attachment, pending-exception and
  native end/ack paths. Android needs a selected SDK/AGP ABI and AAR/lifecycle witness.
  Kotlin/Native needs a selected target/toolchain, klib/framework and native runtime witness.

## Authenticated ordinary Range

`render_kotlin_range_v1` imports the actual `ValidatedRangeRequestV1` on the
original structural render Work. Every Range requires its exact attached binding.
The binding's private wire record is excluded from public source and symbols.
The ordinary `render_kotlin_v1` route rejects Range graphs. Each kind has a private
wrapper over APP `LRange`. Make and at retain APP's `Verdict<…, RangeError>`;
count uses the exact `ULong` count. Those three APP ports are context-free.
Reverse and selected Eq use APP `RangeOps` with the caller's Work. The additive
`render_kotlin_range_debug_v1` route accepts the checked FMT/debug declaration and
exact graph support. The original Range entry rejects Debug without that selection.

To run only the Range fixture, use the offline batch above with the same pinned
Task 61 Core JAR once refreshed for both `ValueWitness.range` and the owned
`RangeDebug.formatOwned` port. Add `renders_authenticated_ranges_and_exports_a_jvm_consumer --exact`
after Cargo's `--test-threads=1` argument and pass `6` to the final JVM process
instead of the Unicode text. Use fresh private scratch so the ordinary and Range
exports never overlap. The fixture covers all eight kinds, signed minima and unsigned
maxima, zero step, wrong-direction empty, full UInt64 count, Int64 minimum step,
reversal and sequence equality, Work refusal and cancellation, and aggregate
retirement. The Debug metadata fixture checks Range then DebugLimits, returns the
owned Result node, and rejects a reordered limits record. Direct Option, List and Tuple2 boundaries use the
actual per-kind APP witness and retain Range projections through release of the
original aggregates. Fixture approvals are synthetic inputs to the actual
DESIGN validator.

APP exposes no public metered Make/at/count variants. The closed
`ValueWitness.range(kind)` witnesses the APP carrier `LRange`, so generated wrappers
adapt it only at direct Option, List and Tuple2 boundaries. Arbitrary nesting of
those adapted wrappers and other direct Range containers require further typed
carrier adapters. Source StateData and Hash require separate qualified joins. The public APP `RangeCodec.derive`
selects a host kind/profile and fixed identity. Generated semantic codec operations
still need the exact approved wire conversion/factory join, a typed bundle and
complete graph codec signatures, including semantic bytes and descriptor/identity
representations. Range codec requests and unsupported derives reject.


### Range Debug support and runtime input

The additive entry joins the original `BindingBuiltinInputV1` for `FMT/debug`
to the same full std package instance as the approved Range binding. It checks
the source signature, ordered UInt32/UInt64 limits fields, nominal SizeError case,
and the actual graph Result. It emits Store context, Range, then DebugLimits,
with an owned APP Result. Exact Graph references are sufficient for this route.
The checked fixture reuses the std declarations from Task 78's
`current-static-capture/diagnostic-binding-input.json` (SHA-256
`b5e8c93d0d1a44657dd5a5a098a5625c23075cb5b4832111a4b809f70309b07f`).
The separately supplied private Range wire approvals remain fixture inputs.

The generated bridge requires APP's public
`RangeDebug.formatOwned(store, range, maxDepth: UInt, maxBytes: ULong):
Call<LOwnedResult<LString, SizeError>>`. APP owns the full-width limit comparisons,
original Work containment, typed SizeError witness, and temporary String cleanup.
The previous Core JAR has only the host `format` operation returning
`Call<Verdict<LString, SizeError>>`. Use a refreshed provider JAR for the grouped
external batch. The fixture passes explicit limits, verifies the success text
after Result release, and exercises small and zero limits and successful full-width limits.


The Debug entry additionally requires independent `KotlinRangeDebugPortApprovalV1`
from the selected Kotlin profile and APP package composition owner. It binds the
exact captured source requirement, revision, and callable symbol to the selected
profile and pinned APP Kotlin `RangeDebug.formatOwned` port. Both returned helper
requirement lists carry that same requirement. Missing or changed requirements
reject before emission. The std H-TEXT helper contract names `catalogue.json` as its
public entry, so the Kotlin profile must supply this explicit approval across the
two public entries. The fixture composes its approval from captured std facts and
the verified APP port. Production qualification still requires the profile/package
owner to issue the approval from its selected APP artifact and admitted LANG std
capture. The APP JAR receipt alone does not approve the H-TEXT mapping.
