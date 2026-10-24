//! The one terminal writer for lwy programs, for people and for AI agents alike.
//!
//! Every byte a command shows goes through an [`Output`]; the print macros are denied by the
//! shared Clippy preset everywhere else. Two modes, chosen once at the process edge:
//!
//! - **Human**: results as text on stdout; messages on stderr as `error: …`, `warning: …`,
//!   `hint: …` (coloured only on a terminal without `NO_COLOR`); progress only on a terminal.
//! - **Json** (`--json`): stdout carries exactly one JSON document per result, never loose text;
//!   messages go to stderr as one JSON object per line (`{"level":"error","message":…}`), so an
//!   agent can parse both streams.
//!
//! The crate reads no environment: the host decides the [`Settings`] (flags, `NO_COLOR`, whether
//! each stream is a terminal) and passes them in. A closed pipe (`lwy … | head`) ends output
//! quietly instead of panicking like `println!`.
//!
//! - `settings` -- [`Mode`] and [`Settings`]
//! - `level`    -- [`Level`] and its human and JSON spellings
//! - `output`   -- [`Output`], the writer
//! - `text`     -- [`Table`], dependency-free aligned text layout
//! - `capture`  -- [`Capture`], an in-memory pair of streams for tests

#![deny(missing_docs)]

mod capture;
mod level;
mod output;
mod settings;
mod text;

pub use capture::Capture;
pub use level::Level;
pub use output::Output;
pub use settings::{Mode, Settings};
pub use text::Table;
