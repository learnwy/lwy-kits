use super::*;

#[test]
fn empty_and_header_only() {
    assert_eq!(Table::default().render(), "");
    assert_eq!(Table::new(Vec::<String>::new()).render(), "");
    assert_eq!(Table::new(["a"]).render(), "a");
}

#[test]
fn aligns_columns_by_widest_cell_and_skips_last_padding() {
    let text = Table::new(["name", "stage"])
        .row(["egress", "closed"])
        .row(["x", "developing"])
        .render();
    assert_eq!(
        text,
        "name    stage\n\
             egress  closed\n\
             x       developing"
    );
    // The header defines column 1's width; rows never add trailing spaces to the last one.
    assert!(!text.lines().any(|line| line.ends_with(' ')));
}

#[test]
fn header_sets_width_when_wider_than_rows() {
    let text = Table::new(["long-header"])
        .row(["x"])
        .row(["yyyy"])
        .render();
    assert_eq!(text, "long-header\nx\nyyyy");
}

#[test]
fn short_rows_pad_with_empty_cells() {
    let text = Table::new(["a", "b"]).row(["one"]).render();
    assert_eq!(text, "a    b\none");
}

#[test]
fn rows_builder_accepts_owned_and_borrowed() {
    let values = [["1", "2"]];
    let text = Table::new(["n", "v"])
        .rows(values)
        .row(std::iter::once("3").chain(std::iter::once("4")))
        .render();
    assert_eq!(text, "n  v\n1  2\n3  4");
}
