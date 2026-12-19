//! `lwy-design-gen <output>` renders a named output to stdout. Supply `--out <path>` or a
//! positional path to write a file, creating parent directories and rewriting the file only
//! when its bytes differ. `lwy-design-gen --list` prints the output names.
//!
//! lwy-design sits below the Rust kit (standards ← design ← kits), so this generator cannot use
//! `lwy-output`. Status and error messages go through [`say`] and [`complain`].

use lwy_design_tokens::Output;
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str =
    "usage: lwy-design-gen <output> [--out <path> | <path>]\n       lwy-design-gen --list";

/// A result line on stdout. A closed pipe ends output quietly.
fn say(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// A message line on stderr.
fn complain(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--list" => {
            for output in Output::ALL {
                say(&output.to_string());
            }
            ExitCode::SUCCESS
        }
        [flag] if flag == "-h" || flag == "--help" => {
            say(USAGE);
            ExitCode::SUCCESS
        }
        args => match parse_output(args) {
            Ok((output, Some(path))) => write(output, path),
            Ok((output, None)) => write_stdout(output),
            Err(message) => {
                complain(&message);
                ExitCode::from(2)
            }
        },
    }
}

fn parse_output(args: &[String]) -> Result<(Output, Option<&Path>), String> {
    let (name, path) = match args {
        [name] => (name, None),
        [name, path] if path != "--out" => (name, Some(Path::new(path))),
        [name, flag, path] if flag == "--out" => (name, Some(Path::new(path))),
        _ => return Err(USAGE.to_owned()),
    };
    let output = name.parse().map_err(|e| format!("error: {e}"))?;
    Ok((output, path))
}

fn write_stdout(output: Output) -> ExitCode {
    match io::stdout().lock().write_all(output.render().as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            complain(&format!("error: stdout: {e}"));
            ExitCode::from(1)
        }
    }
}

fn write(output: Output, path: &Path) -> ExitCode {
    let text = output.render();
    if std::fs::read_to_string(path).ok().as_deref() == Some(text.as_str()) {
        say(&format!("{output}: up to date ({})", path.display()));
        return ExitCode::SUCCESS;
    }
    let written = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text));
    match written {
        Ok(()) => {
            say(&format!("{output}: wrote {}", path.display()));
            ExitCode::SUCCESS
        }
        Err(e) => {
            complain(&format!("error: {}: {e}", path.display()));
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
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
}
