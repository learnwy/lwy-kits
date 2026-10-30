//! `lwy-design-gen <output> <path>`: render one named output from the embedded resources and
//! write it to `<path>` (parent directories are created). `lwy-design-gen --list` prints the
//! output names. The file is rewritten only when its bytes differ.
//!
//! lwy-design sits below the Rust kit (standards ← design ← kits), so this generator cannot use
//! `lwy-output`; [`say`] and [`complain`] are its one writer, with the same `error:` wording, and
//! the shared preset's print-macro lints hold here as everywhere else.

use lwy_design_tokens::Output;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: lwy-design-gen <output> <path>\n       lwy-design-gen --list";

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
        [name, path] => match name.parse::<Output>() {
            Ok(output) => write(output, Path::new(path)),
            Err(e) => {
                complain(&format!("error: {e}"));
                ExitCode::from(2)
            }
        },
        _ => {
            complain(USAGE);
            ExitCode::from(2)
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
