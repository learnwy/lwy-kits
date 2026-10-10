use crate::ProcessError;
use std::io;
use std::process::{Command, Output, Stdio};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

/// Feed input and drain output concurrently, including while waiting for termination.
///
/// The caller owns argv, environment, cwd, and stderr policy. Stdout is captured; stderr is
/// captured only if the caller sets `Stdio::piped()`, otherwise its configured policy remains.
/// A nonzero child exit is returned as `Output`, not an execution error. No retries occur.
///
/// The worker owns a private I/O runtime so this synchronous API also works from a host that
/// already has a Tokio runtime. On failure it kills and reaps the child. On Unix, timeout also
/// kills its process group, including descendants still holding output pipes open.
pub fn run_bounded(
    command: Command,
    input: &[u8],
    timeout: Duration,
) -> Result<Output, ProcessError> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("lwy-process".into())
            .spawn_scoped(scope, move || {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?
                    .block_on(execute(command, input, timeout))
            })?
            .join()
            .map_err(|_| ProcessError::WorkerPanicked)?
    })
}

async fn execute(
    command: Command,
    input: &[u8],
    timeout: Duration,
) -> Result<Output, ProcessError> {
    let mut command = tokio::process::Command::from(command);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);

    let mut child = command.spawn()?;
    let process_id = child.id();
    let stdin = child.stdin.take().expect("stdin was configured as piped");
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let completion = tokio::time::timeout(timeout, async {
        let (_, stdout, stderr, status) = tokio::try_join!(
            feed(stdin, input),
            capture(stdout),
            capture(stderr),
            child.wait()
        )?;
        Ok::<_, io::Error>(Output {
            status,
            stdout,
            stderr,
        })
    })
    .await;

    match completion {
        Ok(Ok(output)) => Ok(output),
        failed => {
            // Dropping the cancelled I/O futures closes their pipe handles before cleanup.
            #[cfg(unix)]
            if let Some(id) = process_id {
                // SAFETY: this group was created for our child. No pointers cross the call.
                unsafe { libc::killpg(id as libc::pid_t, libc::SIGKILL) };
            }
            #[cfg(not(unix))]
            let _ = process_id;
            let _ = child.kill().await;
            let _ = child.wait().await;
            match failed {
                Ok(Err(error)) => Err(ProcessError::Io(error)),
                Err(_) => Err(ProcessError::TimedOut(timeout)),
                Ok(Ok(_)) => unreachable!(),
            }
        }
    }
}

async fn feed(mut stdin: tokio::process::ChildStdin, input: &[u8]) -> io::Result<()> {
    match stdin.write_all(input).await {
        // A command may deliberately exit without consuming all of its context.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

async fn capture<R: AsyncRead + Unpin>(reader: Option<R>) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    if let Some(mut reader) = reader {
        reader.read_to_end(&mut output).await?;
    }
    Ok(output)
}
