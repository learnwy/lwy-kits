use crate::{Output, Settings};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

/// In-memory stdout and stderr for tests: build an [`Output`] with [`Capture::output`], run the
/// code under test, then read what each stream received.
#[derive(Clone, Default)]
pub struct Capture {
    stdout: Arc<Mutex<Vec<u8>>>,
    stderr: Arc<Mutex<Vec<u8>>>,
}

impl Capture {
    /// An empty capture.
    pub fn new() -> Self {
        Self::default()
    }

    /// An [`Output`] that writes into this capture.
    pub fn output(&self, settings: Settings) -> Output {
        Output::new(
            settings,
            Box::new(Stream(Arc::clone(&self.stdout))),
            Box::new(Stream(Arc::clone(&self.stderr))),
        )
    }

    /// Everything written to stdout so far, as UTF-8 (lossy).
    pub fn stdout(&self) -> String {
        read(&self.stdout)
    }

    /// Everything written to stderr so far, as UTF-8 (lossy).
    pub fn stderr(&self) -> String {
        read(&self.stderr)
    }
}

fn read(buffer: &Mutex<Vec<u8>>) -> String {
    let bytes = buffer
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    String::from_utf8_lossy(&bytes).into_owned()
}

struct Stream(Arc<Mutex<Vec<u8>>>);

impl Write for Stream {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut buffer = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        buffer.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
