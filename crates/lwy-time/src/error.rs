//! The one error type for invalid time text and values.

/// Why a date, offset, or timestamp was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TimeError {
    /// The text does not have the expected shape (`YYYY-MM-DD`, RFC 3339, ...).
    #[error("malformed {expected} text")]
    Malformed {
        /// The format that was expected, such as `YYYY-MM-DD` or `RFC 3339`.
        expected: &'static str,
    },
    /// A calendar component is out of range (month 13, February 30, hour 24, ...).
    #[error("{component} is out of range")]
    OutOfRange {
        /// The component that was out of range.
        component: &'static str,
    },
}

impl TimeError {
    pub(crate) const fn malformed(expected: &'static str) -> Self {
        Self::Malformed { expected }
    }

    pub(crate) const fn out_of_range(component: &'static str) -> Self {
        Self::OutOfRange { component }
    }
}
