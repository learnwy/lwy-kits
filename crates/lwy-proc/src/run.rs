use crate::{Captured, Limits, Outcome, Overflow, ProcessError, Stream};
use std::io;
use std::process::{Command, Output, Stdio};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

/// Run a command to completion within `timeout`, requiring its complete output.
///
/// The caller owns argv, environment, cwd, and stderr policy. Stdout is captured; stderr is
/// captured only if the caller sets `Stdio::piped()`, otherwise its configured policy remains.
/// A nonzero child exit is returned as `Output`, not an execution error. No retries occur.
/// Each stream is capped at [`Limits::DEFAULT_MAX_OUTPUT_BYTES`]; a stream past the cap is
/// reported as [`ProcessError::OutputExceeded`], never silently cut. Use [`run_limited`] to
/// choose the cap or to keep a truncated prefix.
pub fn run_bounded(
    command: Command,
    input: &[u8],
    timeout: Duration,
) -> Result<Output, ProcessError> {
    run_limited(command, input, Limits::new(timeout))?.into_complete_output()
}

/// Feed input and drain output concurrently within `limits`, reporting truncation.
///
/// Stdio and failure policy are as for [`run_bounded`]. Past the per-stream cap,
/// [`Overflow::Drain`] keeps draining (so the child never blocks on a full pipe) and the
/// [`Outcome`] counts the dropped bytes; [`Overflow::Terminate`] ends the run with
/// [`ProcessError::OutputExceeded`]. A start failure is [`ProcessError::Spawn`].
///
/// The worker owns a private I/O runtime so this synchronous API also works from a host that
/// already has a Tokio runtime. On failure it kills and reaps the child. On Unix, ending a run
/// early signals its whole process group, including descendants still holding output pipes
/// open: `SIGKILL` at once, or `SIGTERM` and then `SIGKILL` after the termination grace.
pub fn run_limited(
    command: Command,
    input: &[u8],
    limits: Limits,
) -> Result<Outcome, ProcessError> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("lwy-proc".into())
            .spawn_scoped(scope, move || {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?
                    .block_on(execute(command, input, limits))
            })?
            .join()
            .map_err(|_| ProcessError::WorkerPanicked)?
    })
}

async fn execute(command: Command, input: &[u8], limits: Limits) -> Result<Outcome, ProcessError> {
    let mut command = tokio::process::Command::from(command);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);

    #[expect(
        clippy::disallowed_methods,
        reason = "lwy-proc is the bounded runner every other spawn goes through"
    )]
    let spawned = command.spawn();
    let mut child = spawned.map_err(ProcessError::Spawn)?;
    let process_id = child.id();
    let stdin = child.stdin.take().expect("stdin was configured as piped");
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let cap = limits.max_output_bytes();
    let overflow = limits.overflow();
    let stop = {
        let io = async {
            let (_, stdout, stderr, status) = tokio::try_join!(
                feed(stdin, input),
                capture(stdout, Stream::Stdout, cap, overflow),
                capture(stderr, Stream::Stderr, cap, overflow),
                async { child.wait().await.map_err(Stop::Io) }
            )?;
            Ok::<_, Stop>(Outcome {
                status,
                stdout,
                stderr,
                max_output_bytes: cap,
            })
        };
        tokio::pin!(io);
        let stop = match tokio::time::timeout(limits.timeout(), &mut io).await {
            Ok(Ok(outcome)) => return Ok(outcome),
            Ok(Err(stop)) => stop,
            Err(_) => Stop::TimedOut,
        };
        if let Some(grace) = limits.termination_grace() {
            // Keep draining through the grace, so a child that reports while it shuts down does
            // not die of SIGPIPE before it has handled SIGTERM.
            #[cfg(unix)]
            signal_group(process_id, libc::SIGTERM);
            if matches!(stop, Stop::TimedOut) {
                let _ = tokio::time::timeout(grace, &mut io).await;
            }
        }
        stop
    };
    // Dropping the I/O future closed the pipe handles before this cleanup.
    if let (Some(grace), false) = (limits.termination_grace(), matches!(stop, Stop::TimedOut)) {
        let _ = tokio::time::timeout(grace, child.wait()).await;
    }
    #[cfg(unix)]
    signal_group(process_id, libc::SIGKILL);
    #[cfg(not(unix))]
    let _ = process_id;
    let _ = child.kill().await;
    let _ = child.wait().await;
    Err(match stop {
        Stop::Io(error) => ProcessError::Io(error),
        Stop::TimedOut => ProcessError::TimedOut(limits.timeout()),
        Stop::Overflow { stream, dropped } => ProcessError::OutputExceeded {
            stream,
            limit: cap,
            dropped,
        },
    })
}

/// Signal the child's process group (created for it by `process_group(0)`). The group id stays
/// reserved until the child is reaped, which happens only after the last signal.
#[cfg(unix)]
fn signal_group(process_id: Option<u32>, signal: libc::c_int) {
    if let Some(id) = process_id {
        // SAFETY: this group was created for our child. No pointers cross the call.
        unsafe { libc::killpg(id as libc::pid_t, signal) };
    }
}

/// Why the joined I/O stopped before the child finished cleanly.
enum Stop {
    Io(io::Error),
    TimedOut,
    Overflow { stream: Stream, dropped: u64 },
}

async fn feed(mut stdin: tokio::process::ChildStdin, input: &[u8]) -> Result<(), Stop> {
    match stdin.write_all(input).await {
        // A command may deliberately exit without consuming all of its context.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result.map_err(Stop::Io),
    }
}

async fn capture<R: AsyncRead + Unpin>(
    reader: Option<R>,
    stream: Stream,
    cap: usize,
    overflow: Overflow,
) -> Result<Captured, Stop> {
    let mut captured = Captured::default();
    let Some(mut reader) = reader else {
        return Ok(captured);
    };
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = reader.read(&mut chunk).await.map_err(Stop::Io)?;
        if read == 0 {
            return Ok(captured);
        }
        let kept = read.min(cap.saturating_sub(captured.bytes.len()));
        captured.bytes.extend_from_slice(&chunk[..kept]);
        captured.dropped += (read - kept) as u64;
        if overflow == Overflow::Terminate && captured.is_truncated() {
            return Err(Stop::Overflow {
                stream,
                dropped: captured.dropped,
            });
        }
    }
}
