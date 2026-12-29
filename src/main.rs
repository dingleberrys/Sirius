#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
#[cfg(windows)]
mod window;

use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1);
    #[cfg(windows)]
    {
        if args.len() == 0 {
            return match window::open() {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    window::attach_console();
                    eprintln!("sirius: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        window::attach_console();
    }

    let command = match cli::parse(args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("sirius: {message}\nTry 'sirius --help' for usage.");
            return ExitCode::from(2);
        }
    };

    match command.run(io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sirius: {error}");
            ExitCode::FAILURE
        }
    }
}
