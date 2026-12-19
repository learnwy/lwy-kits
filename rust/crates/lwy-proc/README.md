# lwy-proc

Process owner for lwy programs. `run_bounded`, `run_limited`, `Limits`, `Outcome` and
`ProcessError` keep their existing contracts; additive `run_supervised` serves commands needing
cancellation, independent output limits and mandatory OS resource controls.

## Choosing the runner

- `run_bounded` / `run_limited` with `Limits` are the legacy bounded-runner path: a wall-clock
  timeout, per-stream output caps, `Overflow::Drain` or `Overflow::Terminate`, and an optional
  SIGTERM-to-SIGKILL grace. `run_bounded` uses the default 64 MiB cap and returns complete output
  or a `ProcessError`.
- `run_supervised` with `Supervision` is the additive path for one absolute deadline, independent
  stdout/stderr limits, cancellation, explicit per-process resource controls, and sampled group
  RSS monitoring. Its OS-control driver is currently macOS-only; other platforms return
  `UnsupportedControl` before spawn.

```rust,no_run
use lwy_proc::{
    Cancellation, CoreDumpLimit, CpuLimit, DescriptorLimit, GroupRssLimit,
    ResourceLimits, Supervision, run_supervised,
};
use std::{num::NonZeroU64, process::Command, time::{Duration, Instant}};

let deadline = Instant::now() + Duration::from_secs(30); // supplied by the host
let cancellation = Cancellation::new();
let resources = ResourceLimits::new()
    .with_cpu(CpuLimit::seconds(NonZeroU64::new(30).unwrap(), NonZeroU64::new(30).unwrap())?)
    .with_open_files(DescriptorLimit::new(NonZeroU64::new(64).unwrap()))
    .with_core_dump(CoreDumpLimit::DISABLED);
let supervision = Supervision::new(deadline, 16 * 1024 * 1024, 64 * 1024)
    .with_resources(resources)
    .with_group_rss(GroupRssLimit::new(
        NonZeroU64::new(512 * 1024 * 1024).unwrap(), Duration::from_millis(50),
    )?);
let mut command = Command::new("/usr/bin/true");
command.env_clear(); // the host supplies all permitted arguments, environment and cwd
let output = run_supervised(command, &[], supervision, cancellation.clone())?;
assert!(output.status.success());
# Ok::<(), lwy_proc::SupervisedError>(())
```

The host cancels through another clone. Cancellation is one-shot and idempotent; dropping a
clone does not cancel survivors; there is no callback registration. The synchronous runner can
be called from an existing async runtime, but blocking work belongs on the blocking adapter.
Sequential runs sharing a budget receive the same absolute deadline; the library never replaces
it with another full timeout.

## Supervised contract

- Currently implemented on macOS. Other platforms return `UnsupportedControl` before spawn.
  Unrepresentable or unapplicable requested limits are refused before execution. A fixed child
  setup failure prevents exec and is returned as `Spawn`. No requested resource is silently skipped.
- All standard streams become owned pipes. Input is fed concurrently with stdout/stderr drains;
  empty input provides EOF. Each output cap is independent, including zero. Overflow rejects
  the run without returning a truncated prefix. A nonzero exit remains an `Output`.
- CPU seconds, descriptor count and core-file bytes use inherited **per-process** soft/hard
  limits. They are not shared process-group budgets. Omitted resource fields keep inherited
  limits; use `CoreDumpLimit::DISABLED` to require no core files.
- Group RSS is a sampled sum of numeric resident bytes for current group members. Shared pages
  can count in several members. Sampling is not an atomic snapshot; short-lived allocations and
  churn can fall between samples. The configured interval is a scheduling target, not a real-time
  guarantee, and excess can overshoot substantially. This is a kill threshold, not an allocation
  cap. Enumeration truncation, permission errors, malformed samples and arithmetic overflow fail
  closed. No names, arguments, environments, paths or process content are requested by the monitor.
- Nonstandard inherited descriptors are marked close-on-exec in the forked child before resource
  limits are lowered. The fixed setup preserves the standard library's exec-error channel until
  exec. It does not change the parent's descriptors. The host must not concurrently change global
  descriptor limits/kernel descriptor bounds during spawn. No public unsafe callback port exists;
  caller-added pre-exec callbacks are outside this contract and must not be supplied.
- Every child starts in its own process group. The leader remains unreaped until final group
  signalling, preserving its PID/PGID reservation. Normal leader exit also ends same-group
  descendants, even if they have already closed the pipes. Pipes are closed on all errors and
  unwinds; the direct child is reaped. Group signalling repeats until numeric task checks find
  no live member and membership is stable, covering a fork racing the first group traversal.
  Descendants are not claimed as children reaped by this library. Deliberate group/session or
  credential changes require separate host containment. The host must retain permission to
  signal the complete group. Necessary kernel exit/reap work can extend beyond the execution
  deadline; the deadline never authorizes abandoning a running child.
- Hosts must not reap this child through a global reaper or ignore `SIGCHLD`. Loss of the waitable
  leader returns a cleanup error rather than signalling an identifier that may have been reused.
  On macOS, zombie-only `killpg` can return `EPERM`. This is accepted only after observing leader
  exit and proving stable group membership with no live task before the leader is reaped.
- The driver catches unwinding while the owner remains live, then explicitly cleans up and returns
  `WorkerPanicked` or `CleanupFailed` with the original cause. `Drop` is an additional best-effort
  guard. No destructor can guarantee cleanup after host abort, host `SIGKILL`, or power loss.
  Ordinary signal/reap failures are returned, never reported as successful cleanup.

`SupervisedError` is non-exhaustive. Its display text is fixed and excludes command text,
captured output and underlying I/O text. Sources stay available for controlled diagnostics;
hosts must not serialize arbitrary error chains or captured bytes into logs.

This library supplies process mechanisms, not filesystem/network confinement or a general
sandbox. The consumer owns any static platform profile, parameter binding, program provenance,
environment, roots and output parsing, plus cancellation/reference ownership in a request
registry.

## Verification

`cargo test -p lwy-proc -- --test-threads=1` runs unchanged legacy compatibility tests, owned
failure/unwind/drop tests and synthetic public-entry process tests; the ignored child fixture
runs only under the supervised tests. Coverage includes both output caps, stdin/stdout/stderr
pressure, deadline reuse, cancellation races, pre-exec descriptor denial, CPU/FD/core controls,
RSS excess/group churn/descendants, monitor/setup/I/O failure and no late descendant effects.
Repository `make check` and `make test` remain the required gates.

Platform references: [Rust pre-exec safety](https://doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html),
[Apple numeric task information](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/proc_info.h),
[Apple libproc count semantics](https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.c),
[Apple process-group signalling](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_sig.c).
