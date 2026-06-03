use std::process::ExitCode;

use clap::Parser;
use listeners::{Protocol, get_process_by_port};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

/// Port Killer. Kill any process for a given port on your computer.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The port of the process you want to kill
    port: u16,

    /// Send SIGKILL instead of SIGTERM
    #[arg(short, long)]
    force: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let signal = if args.force {
        Signal::SIGKILL
    } else {
        Signal::SIGTERM
    };

    let proc = match get_process_by_port(args.port, Protocol::TCP) {
        Ok(proc) => proc,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    match kill(Pid::from_raw(proc.pid.cast_signed()), signal) {
        Ok(()) => {
            println!(
                "Killed {} (pid {}) on port {}",
                proc.name, proc.pid, args.port
            );
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    }
}
