# C++ ordinary value root port v1

The public C++20 `lwy::app::source_value_ports::clone<T>` declaration in
`include/lwy/app/source-value-ports.hpp` receives the original `work_view`,
original `host_values` composition and a borrowed `value<T>`. It returns
`result<value<T>,value_failure>`. It delegates to that owner's public clone;
the result keeps the exact registered native type and original acquisition,
retirement and failure owners. It creates no store, budget or recovery epoch.

In the source-neutral helper declaration the Work/Value pair is the implicit
call context, T is one ordinary stored logical value — the normal registered
`value<T>` storage: one immutable native node reached through one owned handle,
rather than a special physical result such as a status code or order struct —
the argument is borrowed, and the result owns its newly acquired root lease (the
handle together with its acquisition/retirement reservation on that node). The
result envelope preserves the complete original containment/native failure;
containment here means the original `host_values` composition that holds the
value and its native failure. Source logical value copying continues to share
immutable native nodes through separate leases.

The clone binding identifies the ordinary `value<T>` storage owner used inside the
compiler's private nominal wrapper, where *nominal* means identity by declared
definition (defining package/content/module and full specialization), not by
structural shape or printed spelling. It is not an authored nominal constructor,
a callable Code representation, a Codec family or an affine/control/opaque
representation, and issues no Eq/Hash/Ord/Key/code/resource/scope/loader grant.
The compiler selects those independent ports at their actual Source positions.

The helper contract is frozen in the original request before target Work starts.
Its supporting body-runtime revision comes from the source-owned selected C++
profile/capture producer; its catalogue consumers are the original admitted
catalogue. A selected package is the actual pinned `LwyAppCpp` CMake dependency
with public entry `LwyApp::Cpp`. Metadata selection is neither final generated
body admission nor compilation, package qualification or loaded-code authority.

The same public owner provides `equal<T, Boolean>`. Its original Work/Value
context includes the exact registered Bool witness — a witness is the registered,
typed anchor for a logical kind: the exact native type/operator (with its seed
where one exists) that the port must bind, supplied as physical context rather
than inferred from a name. Two borrowed roots of the
same T are compared through the original native protocol; its full failure is
forwarded before any Bool acquisition. Success boxes the decision through that
original owner. The compiler selects Boolean only at the original Scalar Bool
result position and selects this port only for an original admitted Equal
operation. The port neither registers a protocol nor issues an Eq grant. Its
source declaration has T and Boolean parameters, borrowed left/right T, and an
owned Boolean result. The physical result is an ordinary stored Bool root.

`release<T, Unit>` consumes the selected original root lease with no useful Work.
The explicit Unit template parameter is its logical Scalar Unit marker; it
produces no Unit root. Its physical result is the original lwy_value_status,
including consumed and unconsumed cleanup failures. The caller retains the
original pending cleanup owner and may destroy the carrier only after that
owner settles it. Its source declaration has T and Unit parameters, an Own T
receiver and a Value Unit return. Its result representation is this release
status port, separately selected from the ordinary root clone representation.
It cannot represent an arbitrary Unit expression, resource close, affine
transfer, native Order result, Code or runtime control channel.

`compare<T, Ordering>` receives the original registered type and checked Order
provider in its implicit context, validates their exact native composition and
revision, and delegates to that provider with two borrowed T roots. Its native
Order/provider/pending failure remains intact. Ordering is the logical Int32
comparison marker selected only for an original Compare operation. Its physical
result is `result<lwy_value_order_v1,value_protocol_failure>`, represented by the
compare port rather than by a stored Int32 root. No registration or Ord/Key/seed
authority is created. The original caller interprets this native order through
the selected comparison convention; it cannot publish it as an ordinary value.

The zero-logical-argument `make_unit<T>`, `make_bool<T>`, `make_leaf<T>` and
`make_numeric<T>` ports return an owned ordinary T root through the original
Value/NumericValue owner. Registration and the literal carrier are implicit
physical context: Unit has none, Bool uses bool, byte-backed leaves use the
exact checked bytes, and Numeric uses the original lwy_num_value plus kind.
The compiler selects each against the original Scalar kind, never from a target
name. Scalar code points are encoded in the compiler's original four-byte
little-endian representation before make_leaf. The original leaf validator
remains responsible for String/Bytes/Regex/Scalar content.

`make_range<T,I>` receives the original checked range<I> carrier with its full
u64 count and native kind, binding the original Range witness before boxing.
Its I parameter is physical context, not a new logical parameter. Both numeric
ports preserve the full native failure in the original NumericValue association
(including its diagnostic original status when no recovery is pending), and
forward that association with value_failure. They create no second context,
mark, store, budget or recovery operation. Binding rejection retains its actual
status. These ports are selected only at original Make/Scalar or Make/Range
positions; their literal carriers cannot become Code or arbitrary root inputs.

`update<T,Replacement>` borrows an original Record root and the exact selected
field replacement, with the original registered Record witness and checked field
index in its physical context. Its source signature returns an owned T root.
The selector verifies the original Record/member and optional Presence identity.
The public host_values::record_update port uses one original Core Work operation: it
validates both native inputs, stages immutable child handles using that owner's
bounded metered allocator, and publishes one new Record only after validation.
There are no temporary child leases or child callbacks. Scratch is freed on every
exit without useful Work. Failure preserves both inputs; success owns one new
root whose acquisition/retirement reservation belongs to the original Value owner.
This grants no field visibility; the original checked Source use still controls
access. Compound updates retain their original supplied-field evaluation order.

`project<Parent,Child>` selects an exact immutable child path and optional
original Variant tag in its physical context. The original Core Work validates
the parent, tag, path bounds, depth and final registered type, then acquires only
the final Child lease. No intermediate payload lease escapes or needs Source
retirement; this is the lease confinement rule: a lease stays with the
operation that acquired it, and only the final result lease leaves.
`match<Parent,Boolean>` charges the original Work before inspecting
the tag and boxing Bool; the selector requires the original MatchView/Bool
position. Neither port supplies constructor or visibility authority.

`construct<T,Children...>` uses the original registered result, tag and typed
borrowed children. `construct_case<T,Payload,Children...>` additionally uses the
registered Tuple payload witness. The Core owner validates that the original
Variant member has that exact payload type and stages/publishes Tuple plus
Variant in one Work operation. The temporary Tuple is component-private; its
children remain pinned by caller leases on failure and by the Variant on success,
so its rollback requires no last-child callback or Source temporary lease.
Only the final result leaves the Core owner. Constructor specializations named
construct_N and case_N are frozen from original graph field arities before any
output exists. Their type parameters are result, optional physical payload, then
ordered child types; each logical child is borrowed and the result is owned.

`make_sequence<T,Child>`, `make_set<T,Child>` and `make_map<T,K,V>` receive typed
borrowed columns plus caller-prepaid handle staging. Their logical parameter
positions denote those columns, represented by the corresponding collection
port rather than a scalar root clone. The result is an ordinary stored root.
Array length remains the original u64 schema length. Map/Set require the actual
checked_key in the original context, preserving its registration, native
composition and explicit seed; these constructors issue no Key or Hash grant.
The original SDK validates each column and performs native construction through
that same Work/Value owner. No erased payload vector or Source interpreter is
introduced.

The generated Never wrapper has the actual uninhabited registered-root carrier
used by formal field/return positions. Root representation metadata can describe
that carrier in an impossible value position. It issues no producing path:
Scalar Never has no Make/Clone/Release operation, its native schema accepts no
constructor, and original Source inhabitedness checks remain mandatory. This
allows an uninhabited product's formal signature to be described without claiming
that a Never value was acquired or that a function returning Never completed.

`numeric_unary<T>` and `numeric_binary<L,R>` are direct scalar native-call ports.
Their exact original numeric witnesses, kinds and selected operation are physical
context alongside the same Work/NumericValue owner. Logical operands have Value
ownership; their prepared physical roots are borrowed for the duration of the
call and remain with the Source caller for retirement. The result is a Value
scalar represented by its ordinary stored root, physically returned through
`result<value<T>,value_failure>`. These ports move the one acquired result lease
out immediately, preserving native failure, primary, reason, origin and original
pending association. They create no intermediate payload root, second mark,
recovery context, cleanup replay or new budget. They cannot project a settled
numeric status into a Source Result error family. The compiler selects these
ports only when the original canonical binding has one/two scalar Value inputs
and its exact direct scalar result is the first operand type. Original catalogue
selection still determines operation/kinds; this helper grants no arbitrary leaf
or arithmetic-domain semantics. Result-producing native bindings need their own
original temporary-root retention and domain projection producer.

The fixed numeric_result_unary, numeric_result_binary and numeric_result_pair
bindings select the real source_numeric_ports::unary/binary/div_rem entry points
in source-numeric-ports.hpp. They retain original scalar Value operands and the
exact Graph Result Value return; pair additionally requires the original
BigInt/BigInt input and Tuple<BigInt,BigInt> success. Original witnesses/kinds,
operator, success wrapper, exact Result ok/error constructors and original std
error case map form the implicit compiler-selected physical context. These are
synchronous typed compiler continuations, not stored user callbacks or a native
callback-frame capability.

The SDK invokes the original NumericValue operation once. A stopped Work,
containment failure or pending original recovery association is forwarded intact.
Only an original settled native domain failure reaches the selected Source case
map; an unmatched status is forwarded, never guessed into a case. The actual
compiler IR retains the constructor operations selected by the writer (the C++
emitter that writes the IR and emitted declarations) as well as independent
original selections and exact source spans.

Success/error constructors nest source_numeric_ports::payload over their actual
typed child results. Each level builds its parent and then calls the child's
original value::retire_once through its typed compiler continuation. Thus all
intermediate roots end in reverse acquisition order before candidate publication.
A failed constructor remains primary while secondary retirement remains with its
original prepaid sink. A successful candidate whose child cleanup fails is itself
retired once and suppressed. No local destructor retries a transferred handle,
and no pending cleanup is converted to Source success. Ordinary caller argument
retirement remains with its original Source frame. These ports create no new
Work, budget, store, mark or recovery issuer and grant no runtime/loader authority.
