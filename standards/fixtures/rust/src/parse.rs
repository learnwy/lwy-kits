use std::fmt;

/// An entry that is not an integer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub entry: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not an integer: {:?}", self.entry)
    }
}

impl std::error::Error for ParseError {}

/// Splits on commas and parses each trimmed entry.
pub fn integers(input: &str) -> Result<Vec<i64>, ParseError> {
    input
        .split(',')
        .map(str::trim)
        .map(|entry| {
            entry.parse().map_err(|_| ParseError {
                entry: entry.to_owned(),
            })
        })
        .collect()
}
