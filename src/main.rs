//! Command-line entry point. Collect once, render once, then exit.

use std::env;
use std::io;
use std::io::{IsTerminal, Write};
use std::process::ExitCode;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod platform;
mod report;
mod snapshot;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!("meowfetch is for windows and linux");

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "meowfetch: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let mut no_color = false;
    let mut stdout = io::stdout().lock();
    for argument in env::args_os().skip(1) {
        match argument.to_str() {
            Some("--no-color") => no_color = true,
            Some("--help" | "-h") => {
                stdout.write_all(
                    b"Usage: meowfetch [--no-color]\n\n\
                      \x20 --no-color  Disable ANSI colors\n\
                      \x20 -h, --help  Show help\n\
                      \x20 -V, --version  Show version\n",
                )?;
                return stdout.flush();
            }
            Some("--version" | "-V") => {
                writeln!(stdout, "meowfetch {}", env!("CARGO_PKG_VERSION"))?;
                return stdout.flush();
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unknown argument {argument:?}; see --help"),
                ));
            }
        }
    }

    let allow_color = !no_color
        && !env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
        && env::var_os("TERM").as_deref() != Some(std::ffi::OsStr::new("dumb"))
        && stdout.is_terminal();
    let snapshot = platform::collect();
    platform::write_report(&mut stdout, &snapshot, allow_color)
}
