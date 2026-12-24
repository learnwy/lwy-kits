//! Dependency-free text layout shared by every human-facing renderer: the aligned
//! [`Table`]. These are pure string transforms — no IO, no domain semantics — so time,
//! filesystem, and command formatting belong in their own kits, not here.
//!
//! Column width is measured in Unicode code points (not display cells); current columns are
//! ASCII. A consumer that needs East-Asian-width alignment adds that as a measured second case.

/// An aligned, header-led text table.
///
/// Columns are padded to the width of their widest cell (header included) with a two-space
/// gutter; the last column is left unpadded so long trailing values never emit ragged trailing
/// spaces. Build with [`Table::new`], add [`Table::row`]s, and [`Table::render`].
///
/// ```
/// let text = lwy_output::Table::new(["name", "stage"])
///     .row(["egress", "closed"])
///     .row(["x", "developing"])
///     .render();
/// assert_eq!(
///     text,
///     "name    stage\n\
///      egress  closed\n\
///      x       developing"
/// );
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Starts a table whose headers define the column count and order.
    pub fn new<I, H>(headers: I) -> Self
    where
        I: IntoIterator<Item = H>,
        H: Into<String>,
    {
        Self {
            headers: headers.into_iter().map(Into::into).collect(),
            rows: Vec::new(),
        }
    }

    /// Appends one row, in the header's column order.
    pub fn row<I, C>(mut self, cells: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<String>,
    {
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self
    }

    /// Appends many rows.
    pub fn rows<I, II, C>(mut self, rows: I) -> Self
    where
        I: IntoIterator<Item = II>,
        II: IntoIterator<Item = C>,
        C: Into<String>,
    {
        for row in rows {
            self = self.row(row);
        }
        self
    }

    /// Renders the header and rows as newline-joined lines.
    ///
    /// An empty table (no headers) renders to an empty string. A row shorter than the headers
    /// is padded with empty cells; a longer row is a programmer error caught in debug builds
    /// and trimmed in release.
    pub fn render(&self) -> String {
        if self.headers.is_empty() {
            return String::new();
        }
        let column_count = self.headers.len();
        let mut widths: Vec<usize> = self.headers.iter().map(|h| h.chars().count()).collect();
        let mut lines: Vec<Vec<String>> = vec![self.headers.clone()];
        for row in &self.rows {
            debug_assert!(
                row.len() <= column_count,
                "table row has {} cells, headers define {column_count}",
                row.len()
            );
            let mut cells = row.clone();
            cells.resize(column_count, String::new());
            for (width, cell) in widths.iter_mut().zip(&cells) {
                *width = (*width).max(cell.chars().count());
            }
            lines.push(cells);
        }
        let last = column_count - 1;
        lines
            .into_iter()
            .map(|cells| {
                cells
                    .into_iter()
                    .enumerate()
                    .map(|(index, cell)| {
                        if index == last {
                            cell
                        } else {
                            format!("{cell:<width$}", width = widths[index])
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("  ")
                    .trim_end()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests;
