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
