# C++ compiled Source entry port v1

`lwy::app::source_code_ports::invoke` in source-code-ports.hpp invokes the
original compiler-private Code entry on its original prepared Source execution.
Execution, parent Work, exact bound Types family and typed SourceProviders are
its implicit context. Code contains a typed noexcept entry pointer, privately
constructed only by the original SourceModule; the SDK is its declared friend.
Arguments stay typed and preserve the original Value/Own/Borrow and return
ownership. Own arguments move once. The result is the original source_result<R>,
including first failure, native pending association and once-only result transfer.

This is a direct compiled-entry Call (Leaf), not a native higher-order helper
that requests a Source callback through Begin/Resume/Cancel channels. It does
not appoint callback request/reply/acknowledgement types. The original entry
checks its execution/program/family before acquiring arguments. Calling it in
an inappropriate execution phase is a contract rejection, with no fallback or
useful-work replay. Native higher-order bindings keep their own actual framed
convention and controls.

The source-neutral contract specializes each original Callable graph position
before emission. Generic parameters are result, Code, Family, Providers, then
the ordered argument types. The Code parameter is borrowed; the remaining
parameter and return ownership and effects are the original checked signature.
The current issuer selects synchronous compiled entries only. Code is a
compiler-only function reference, separately represented from value<Callable>
stored groups/captures; it cannot issue a stored Callable, Codec, affine loan,
Scope, loaded-code, CoreR06 or native-library capability. Actual code loading
still requires the original G/Op, co-build/archive and qualified-loader chain.

The helper contract is frozen in the original request, with the original
admitted catalogue and selected body-runtime revision. Its public SDK package
is the actual pinned LwyAppCpp/LwyApp::Cpp dependency. This metadata and header
source are not a compilation, link, package or loaded-code qualification.
