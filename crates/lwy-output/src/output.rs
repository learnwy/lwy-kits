use crate::{Level, Mode, Settings};
use serde::Serialize;
use std::io::{self, Write};

const RESET: &str = "\x1b[0m";

/// The terminal writer: results on stdout, messages and progress on stderr.
///
/// Write failures never panic. A closed pipe marks that stream finished and later writes to it
/// are dropped; any other write error is dropped too, since a program that cannot write to its
/// own terminal has nowhere better to report it.
pub struct Output {
    settings: Settings,
    stdout: Box<dyn Write + Send>,
    stderr: Box<dyn Write + Send>,
    stdout_closed: bool,
    stderr_closed: bool,
}

impl Output {
    /// Write to the process's stdout and stderr.
    pub fn stdio(settings: Settings) -> Self {
        Self::new(settings, Box::new(io::stdout()), Box::new(io::stderr()))
    }

    /// Write to the given streams (a file, a buffer, a [`crate::Capture`]).
    pub fn new(
        settings: Settings,
        stdout: Box<dyn Write + Send>,
        stderr: Box<dyn Write + Send>,
    ) -> Self {
        Self {
            settings,
            stdout,
            stderr,
            stdout_closed: false,
            stderr_closed: false,
        }
    }

    /// The settings this writer renders with.
    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// Whether stdout carries JSON (the command's `--json`).
    pub fn is_json(&self) -> bool {
        self.settings.mode == Mode::Json
    }

    /// A command's result: `value` as one pretty-printed JSON document in JSON mode, otherwise
    /// the text `human` builds (only called in human mode). An empty text writes nothing.
    pub fn result<T: Serialize + ?Sized>(
        &mut self,
        value: &T,
        human: impl FnOnce() -> String,
    ) -> Result<(), serde_json::Error> {
        match self.settings.mode {
            Mode::Json => {
                let document = serde_json::to_string_pretty(value)?;
                self.write_stdout(&document);
            }
            Mode::Human => {
                let text = human();
                if !text.is_empty() {
                    self.write_stdout(&text);
                }
            }
        }
        Ok(())
    }

    /// One line of result text on stdout. In JSON mode stdout is reserved for the JSON
    /// document, so the line becomes an `info` message on stderr instead.
    pub fn line(&mut self, text: &str) {
        match self.settings.mode {
            Mode::Human => self.write_stdout(text),
            Mode::Json => self.message(Level::Info, text),
        }
    }

    /// Bytes a protocol defines exactly (a hook decision, a status line, a passthrough
    /// document), written to stdout unchanged in either mode with no newline added.
    pub fn raw(&mut self, payload: &str) {
        if self.stdout_closed {
            return;
        }
        let written = self
            .stdout
            .write_all(payload.as_bytes())
            .and_then(|()| self.stdout.flush());
        self.stdout_closed |= is_closed(&written);
    }

    /// An interactive prompt (`Continue? [y/N] `) on stderr, exactly as given with no newline,
    /// so the answer is typed on the same line and stdout stays free for the result.
    pub fn prompt(&mut self, text: &str) {
        if self.stderr_closed {
            return;
        }
        let written = self
            .stderr
            .write_all(text.as_bytes())
            .and_then(|()| self.stderr.flush());
        self.stderr_closed |= is_closed(&written);
    }

    /// A message on stderr: `error: …`, `warning: …`, `hint: …`, or a plain note.
    pub fn message(&mut self, level: Level, text: &str) {
        let rendered = match self.settings.mode {
            Mode::Json => {
                serde_json::json!({ "level": level.as_str(), "message": text }).to_string()
            }
            Mode::Human => match level.ansi().filter(|_| self.settings.color) {
                Some(style) => {
                    let label = level.prefix().trim_end_matches(' ');
                    format!("{style}{label}{RESET} {text}")
                }
                None => format!("{}{text}", level.prefix()),
            },
        };
        self.write_stderr(&rendered);
    }

    /// `error: …` on stderr.
    pub fn error(&mut self, text: &str) {
        self.message(Level::Error, text);
    }

    /// `warning: …` on stderr.
    pub fn warning(&mut self, text: &str) {
        self.message(Level::Warning, text);
    }

    /// `hint: …` on stderr.
    pub fn hint(&mut self, text: &str) {
        self.message(Level::Hint, text);
    }

    /// A plain note on stderr.
    pub fn info(&mut self, text: &str) {
        self.message(Level::Info, text);
    }

    /// A progress line on stderr, shown only to a person at a terminal.
    pub fn progress(&mut self, text: &str) {
        if self.settings.mode == Mode::Human && self.settings.progress {
            self.write_stderr(text);
        }
    }

    fn write_stdout(&mut self, text: &str) {
        if self.stdout_closed {
            return;
        }
        let written = writeln!(self.stdout, "{text}").and_then(|()| self.stdout.flush());
        self.stdout_closed |= is_closed(&written);
    }

    fn write_stderr(&mut self, text: &str) {
        if self.stderr_closed {
            return;
        }
        let written = writeln!(self.stderr, "{text}").and_then(|()| self.stderr.flush());
        self.stderr_closed |= is_closed(&written);
    }
}

fn is_closed(written: &io::Result<()>) -> bool {
    matches!(written, Err(error) if error.kind() == io::ErrorKind::BrokenPipe)
}

#[cfg(test)]
#[path = "output/tests.rs"]
mod tests;
