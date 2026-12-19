use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout};
use std::time::Duration;

use crate::{Stream, SupervisedError};

pub(super) struct Pipes {
    stdin: Option<ChildStdin>,
    stdout: Capture<ChildStdout>,
    stderr: Capture<ChildStderr>,
    written: usize,
}

impl Pipes {
    pub fn new(child: &mut Child, stdout_limit: usize, stderr_limit: usize) -> io::Result<Self> {
        let pipes = Self {
            stdin: child.stdin.take(),
            stdout: Capture::new(child.stdout.take(), Stream::Stdout, stdout_limit),
            stderr: Capture::new(child.stderr.take(), Stream::Stderr, stderr_limit),
            written: 0,
        };
        for fd in [
            pipes.stdin.as_ref().map(AsRawFd::as_raw_fd),
            pipes.stdout.fd(),
            pipes.stderr.fd(),
        ]
        .into_iter()
        .flatten()
        {
            // SAFETY: these owned pipe descriptors are live; existing status flags are kept.
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(pipes)
    }

    pub fn step(&mut self, input: &[u8]) -> Result<(), SupervisedError> {
        if self.written == input.len() {
            self.stdin = None;
        }
        if let Some(stdin) = &mut self.stdin {
            let end = input.len().min(self.written.saturating_add(64 * 1024));
            match stdin.write(&input[self.written..end]) {
                Ok(0) => return Err(SupervisedError::Io(io::ErrorKind::WriteZero.into())),
                Ok(written) => self.written += written,
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => self.stdin = None,
                Err(error) if retry(&error) => {}
                Err(error) => return Err(SupervisedError::Io(error)),
            }
        }
        self.stdout.step()?;
        self.stderr.step()
    }

    pub fn drained(&self) -> bool {
        self.stdout.reader.is_none() && self.stderr.reader.is_none()
    }

    pub fn poll(&self, wait: Duration) -> io::Result<()> {
        let mut fds = [
            pollfd(self.stdin.as_ref().map(AsRawFd::as_raw_fd), libc::POLLOUT),
            pollfd(self.stdout.fd(), libc::POLLIN),
            pollfd(self.stderr.fd(), libc::POLLIN),
        ];
        // Round down: a sub-millisecond deadline must not be rounded past its boundary.
        let millis = wait.as_millis().min(i32::MAX as u128) as i32;
        // SAFETY: poll receives the complete initialized local descriptor array.
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, millis) } < 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
        Ok(())
    }

    pub fn output(self) -> (Vec<u8>, Vec<u8>) {
        (self.stdout.bytes, self.stderr.bytes)
    }
}

fn pollfd(fd: Option<RawFd>, events: libc::c_short) -> libc::pollfd {
    libc::pollfd {
        fd: fd.unwrap_or(-1),
        events,
        revents: 0,
    }
}

fn retry(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

struct Capture<R> {
    reader: Option<R>,
    bytes: Vec<u8>,
    stream: Stream,
    limit: usize,
}

impl<R: Read + AsRawFd> Capture<R> {
    fn new(reader: Option<R>, stream: Stream, limit: usize) -> Self {
        Self {
            reader,
            bytes: Vec::new(),
            stream,
            limit,
        }
    }

    fn fd(&self) -> Option<RawFd> {
        self.reader.as_ref().map(AsRawFd::as_raw_fd)
    }

    fn step(&mut self) -> Result<(), SupervisedError> {
        let Some(reader) = &mut self.reader else {
            return Ok(());
        };
        let mut buffer = [0; 64 * 1024];
        match reader.read(&mut buffer) {
            Ok(0) => self.reader = None,
            Ok(read) => {
                if read > self.limit.saturating_sub(self.bytes.len()) {
                    return Err(SupervisedError::OutputExceeded {
                        stream: self.stream,
                        limit: self.limit,
                    });
                }
                self.bytes
                    .try_reserve(read)
                    .map_err(|_| SupervisedError::Io(io::ErrorKind::OutOfMemory.into()))?;
                self.bytes.extend_from_slice(&buffer[..read]);
            }
            Err(error) if retry(&error) => {}
            Err(error) => return Err(SupervisedError::Io(error)),
        }
        Ok(())
    }
}
