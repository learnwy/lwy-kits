use super::*;

#[test]
fn names_round_trip_and_unknown_names_list_the_choices() {
    for output in Output::ALL {
        assert_eq!(output.name().parse::<Output>(), Ok(output));
    }
    let err = "scss".parse::<Output>().unwrap_err();
    assert_eq!(
        err.to_string(),
        "unknown output `scss`; expected one of: css, swift, kotlin, gtk-css, rust-tokens, \
             winui-xaml, csharp-tokens, icons-rust, icons-ts, icons-glyphs, icons-swift, \
             icons-kotlin, countries-ts, countries-swift"
    );
}

#[test]
fn every_output_renders_deterministically() {
    for output in Output::ALL {
        let text = output.render();
        assert!(!text.is_empty(), "{output}");
        assert_eq!(text, output.render(), "{output}");
        assert!(text.ends_with('\n'), "{output}");
    }
}
