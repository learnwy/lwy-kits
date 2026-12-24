use super::*;

#[test]
fn token_commands_accept_stdout_and_both_file_forms() {
    let path = "theme/Tokens.kt";
    for output in [Output::Css, Output::Swift, Output::Kotlin] {
        let name = output.name();
        assert_eq!(parse_output(&[name.into()]), Ok((output, None)));
        for args in [vec![name, path], vec![name, "--out", path]] {
            let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
            assert_eq!(parse_output(&args), Ok((output, Some(Path::new(path)))));
        }
    }
}

#[test]
fn out_requires_a_path() {
    assert!(parse_output(&["kotlin".into(), "--out".into()]).is_err());
}
