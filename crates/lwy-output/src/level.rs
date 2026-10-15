/// The kind of a message on stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The command failed, or part of it did.
    Error,
    /// Something the reader should look at; the command still succeeded.
    Warning,
    /// A suggested next step.
    Hint,
    /// A neutral note: what is happening, where a result went.
    Info,
}

impl Level {
    /// The word JSON consumers match on.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Hint => "hint",
            Self::Info => "info",
        }
    }

    /// The human prefix before the message (`error: `), empty for [`Level::Info`].
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            Self::Error => "error: ",
            Self::Warning => "warning: ",
            Self::Hint => "hint: ",
            Self::Info => "",
        }
    }

    /// The ANSI style for the prefix: bold red, bold yellow, cyan.
    pub(crate) fn ansi(self) -> Option<&'static str> {
        match self {
            Self::Error => Some("\x1b[1;31m"),
            Self::Warning => Some("\x1b[1;33m"),
            Self::Hint => Some("\x1b[36m"),
            Self::Info => None,
        }
    }
}
