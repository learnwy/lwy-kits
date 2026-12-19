/// What stdout carries: text for a person, or JSON for a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Text results; prefixed, optionally coloured messages.
    Human,
    /// One JSON document per result on stdout; JSON-line messages on stderr.
    Json,
}

/// How an [`crate::Output`] renders, decided once at the process edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Human or JSON.
    pub mode: Mode,
    /// ANSI colour on stderr messages (human mode only).
    pub color: bool,
    /// Transient progress lines on stderr (human mode only).
    pub progress: bool,
}

impl Settings {
    /// The usual choice for a command-line program. `json` is the `--json` flag (or an
    /// equivalent the host honours); `stderr_is_terminal` and `no_color` are read by the host
    /// (`std::io::IsTerminal`, the `NO_COLOR` variable). Colour and progress are for a person
    /// watching a terminal, so JSON mode and redirected stderr get neither.
    pub fn for_terminal(json: bool, stderr_is_terminal: bool, no_color: bool) -> Self {
        let human = !json;
        Self {
            mode: if json { Mode::Json } else { Mode::Human },
            color: human && stderr_is_terminal && !no_color,
            progress: human && stderr_is_terminal,
        }
    }

    /// Plain human text with no colour or progress: services, hooks, and tests.
    pub fn plain() -> Self {
        Self::for_terminal(false, false, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_mode_never_colours_or_shows_progress() {
        let settings = Settings::for_terminal(true, true, false);
        assert_eq!(settings.mode, Mode::Json);
        assert!(!settings.color);
        assert!(!settings.progress);
    }

    #[test]
    fn colour_needs_a_terminal_and_no_no_color() {
        assert!(Settings::for_terminal(false, true, false).color);
        assert!(!Settings::for_terminal(false, true, true).color);
        assert!(!Settings::for_terminal(false, false, false).color);
        assert!(Settings::for_terminal(false, true, true).progress);
        assert_eq!(Settings::plain().mode, Mode::Human);
    }
}
