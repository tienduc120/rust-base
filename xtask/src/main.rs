//! `cargo xtask`: the repository's single command surface (AGENTS.md). The work is in the `gates` crate; a repository
//! adds its own commands here, beside the flattened ones.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "cargo xtask",
    about = "The repository's single command surface: gates, guard, and generator."
)]
struct Cli {
    #[command(subcommand)]
    command: gates::Command,
}

fn main() -> ExitCode {
    Cli::parse().command.run(env!("CARGO_MANIFEST_DIR"))
}
