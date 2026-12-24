use crate::core::text::{PlaceholderError, Segment, placeholders, plural_names, segments};

fn lit(s: &str) -> Segment<'_> {
    Segment::Literal(s.to_owned())
}

#[test]
fn a_block_splits_into_branches_with_the_count_as_a_placeholder() {
    let parts = segments("Pushed {n, plural, one {# branch} other {# branches to {r}}}.")
        .expect("a valid block");
    let [
        Segment::Literal(head),
        Segment::Plural(block),
        Segment::Literal(tail),
    ] = parts.as_slice()
    else {
        panic!("{parts:?}");
    };
    assert_eq!((head.as_str(), tail.as_str()), ("Pushed ", "."));
    assert_eq!(block.name, "n");
    assert_eq!(
        block.forms[1],
        (
            "other",
            vec![
                Segment::Placeholder("n"),
                lit(" branches to "),
                Segment::Placeholder("r"),
            ]
        )
    );
    assert_eq!(
        placeholders("{n, plural, one {#} other {# of {r}}}").unwrap(),
        ["n", "r"]
    );
    assert_eq!(plural_names("{n, plural, other {#}} {m}").unwrap(), ["n"]);
}

#[test]
fn malformed_blocks_are_rejected_with_a_reason() {
    for bad in [
        "{n, select, a {x} other {y}}",
        "{n, plural, one {#}}",
        "{n, plural, single {#} other {#}}",
        "{n, plural, one {#} one {#} other {#}}",
        "{n, plural, one {# {m, plural, other {#}}} other {#}}",
        "{n, plural, other {#}",
        "{n, plural other {#}}",
        "{n, plural, other #}",
    ] {
        assert!(
            matches!(segments(bad), Err(PlaceholderError::Plural(_))),
            "{bad}: {:?}",
            segments(bad)
        );
    }
    assert!(matches!(
        segments("{n, plural, other {{1x}}}"),
        Err(PlaceholderError::BadName(_))
    ));
}

#[test]
fn plain_placeholders_and_doubled_braces_still_parse_around_a_block() {
    assert_eq!(
        segments("{{x}} {n, plural, other {#}}}}").unwrap(),
        vec![
            lit("{x} "),
            Segment::Plural(super::Plural {
                name: "n",
                forms: vec![("other", vec![Segment::Placeholder("n")])],
            }),
            lit("}"),
        ]
    );
}
