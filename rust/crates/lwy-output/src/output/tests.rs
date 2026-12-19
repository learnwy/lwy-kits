use crate::{Capture, Level, Mode, Output, Settings};
use std::io::{self, Write};

fn human() -> Settings {
    Settings::plain()
}

fn json() -> Settings {
    Settings::for_terminal(true, false, true)
}

#[test]
fn human_results_are_text_and_messages_are_prefixed_on_stderr() {
    let capture = Capture::new();
    let mut out = capture.output(human());
    out.result(&serde_json::json!({ "ok": true }), || "all good".into())
        .unwrap();
    out.line("second line");
    out.error("it broke");
    out.warning("look here");
    out.hint("try again");
    out.info("wrote report.pdf");
    assert_eq!(capture.stdout(), "all good\nsecond line\n");
    assert_eq!(
        capture.stderr(),
        "error: it broke\nwarning: look here\nhint: try again\nwrote report.pdf\n"
    );
}

#[test]
fn json_mode_keeps_stdout_to_one_document_and_messages_as_json_lines() {
    let capture = Capture::new();
    let mut out = capture.output(json());
    out.result(&serde_json::json!({ "files": 2 }), || {
        unreachable!("no text in json mode")
    })
    .unwrap();
    out.line("a stray line");
    out.error("it broke");
    let stdout: serde_json::Value = serde_json::from_str(&capture.stdout()).unwrap();
    assert_eq!(stdout["files"], 2);
    let messages: Vec<serde_json::Value> = capture
        .stderr()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(messages[0]["level"], "info");
    assert_eq!(messages[0]["message"], "a stray line");
    assert_eq!(messages[1]["level"], "error");
    assert!(out.is_json());
}

#[test]
fn colour_wraps_only_the_label() {
    let capture = Capture::new();
    let mut out = capture.output(Settings::for_terminal(false, true, false));
    out.message(Level::Warning, "careful");
    assert_eq!(capture.stderr(), "\x1b[1;33mwarning:\x1b[0m careful\n");
}

#[test]
fn progress_shows_only_to_a_person_at_a_terminal() {
    let capture = Capture::new();
    capture.output(human()).progress("hidden: not a terminal");
    capture
        .output(Settings::for_terminal(true, true, false))
        .progress("hidden: json");
    capture
        .output(Settings::for_terminal(false, true, true))
        .progress("shown");
    assert_eq!(capture.stderr(), "shown\n");
}

#[test]
fn raw_payloads_pass_through_unchanged_in_either_mode() {
    let capture = Capture::new();
    capture.output(json()).raw("{\"decision\":\"deny\"}");
    capture.output(human()).raw("status");
    assert_eq!(capture.stdout(), "{\"decision\":\"deny\"}status");
    assert_eq!(Settings::plain().mode, Mode::Human);
}

#[test]
fn a_prompt_goes_to_stderr_without_a_newline_in_either_mode() {
    let capture = Capture::new();
    capture.output(human()).prompt("Continue? [y/N] ");
    capture.output(json()).prompt("Pick: ");
    assert_eq!(capture.stderr(), "Continue? [y/N] Pick: ");
    assert_eq!(capture.stdout(), "");
}

/// A stream whose reader has gone away, like `lwy … | head` after `head` exits.
struct ClosedPipe;

impl Write for ClosedPipe {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_closed_pipe_ends_output_without_panicking() {
    let capture = Capture::new();
    let mut out = Output::new(human(), Box::new(ClosedPipe), Box::new(ClosedPipe));
    for _ in 0..3 {
        out.line("dropped");
        out.error("dropped");
        out.raw("dropped");
    }
    // A separate capture is untouched: nothing leaked anywhere.
    assert_eq!(capture.stdout(), "");
}
