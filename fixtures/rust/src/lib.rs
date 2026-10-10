//! Fixture for `make check`: rustfmt with `rust/rustfmt.toml` and Clippy with the preset must
//! leave this crate unchanged and silent.

// Grouped by concern, not alphabetically; `reorder_modules = false` keeps this order.
pub mod parse;
pub mod format;

/// Parses a comma-separated list of integers and renders it back in canonical form.
pub fn normalize(input: &str) -> Result<String, parse::ParseError> {
    let values = parse::integers(input)?;
    Ok(format::list(&values))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_spacing() {
        assert_eq!(normalize(" 1,2 , 3").unwrap(), "1, 2, 3");
    }
}
