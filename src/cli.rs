use std::ffi::OsString;
use std::io::{self, Write};

const VERSION: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
const HELP: &str = "\
Usage: sirius [COMMAND]

  info           Show the platform and working directory
  -h, --help     Show this help
  -V, --version  Show the version";

pub enum Command {
    Help,
    Version,
    Info,
}

pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let Some(arg) = args.next() else {
        return Ok(Command::Help);
    };
    let command = match arg.to_str() {
        Some("-h" | "--help" | "help") => Command::Help,
        Some("-V" | "--version") => Command::Version,
        Some("info") => Command::Info,
        _ => return Err(format!("unknown command {arg:?}")),
    };
    if let Some(extra) = args.next() {
        return Err(format!("unexpected argument {extra:?}"));
    }
    Ok(command)
}

impl Command {
    pub fn run(self, mut output: impl Write) -> io::Result<()> {
        match self {
            Self::Help => writeln!(output, "{VERSION}\n\n{HELP}"),
            Self::Version => writeln!(output, "{VERSION}"),
            Self::Info => {
                let directory = std::env::current_dir()?;
                writeln!(output, "{VERSION}")?;
                writeln!(
                    output,
                    "Platform: {} ({})",
                    std::env::consts::OS,
                    std::env::consts::ARCH
                )?;
                writeln!(output, "Working directory: {}", directory.display())
            }
        }
    }
}
