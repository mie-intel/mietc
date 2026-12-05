mod config;
mod lang;
mod output;
mod problem;
mod verdict;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use output::ColorChoice;

#[derive(Parser)]
#[command(name = "mietc", version, about = "Prepare, verify and grade tcframe/DOMjudge problem folders")]
struct Cli {
    /// When to use colors
    #[arg(long, global = true, value_enum, default_value_t = ColorChoice::Auto)]
    color: ColorChoice,
    /// Number of solutions graded in parallel
    #[arg(long, global = true)]
    jobs: Option<usize>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new problem folder
    Init { slug: String },
    /// Compile spec, solutions, scorer and communicator
    Compile {
        /// all | spec | solution | scorer | communicator | solutions
        #[arg(default_value = "all")]
        what: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Generate test cases into tc/
    Gen { #[arg(default_value = ".")] path: PathBuf },
    /// Run verifier.py on samples and tc/
    Verify { #[arg(default_value = ".")] path: PathBuf },
    /// Grade one solution (default: the model solution)
    Grade {
        solution: Option<PathBuf>,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Run every test case and show each one
        #[arg(long)]
        full: bool,
    },
    /// Grade the model and every solution in solutions/ against expected verdicts
    GradeAlt {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        full: bool,
    },
    /// Add solutions/ files to config.json and report conflicts
    Sync { #[arg(default_value = ".")] path: PathBuf },
    /// Print the resolved configuration and toolchain
    Config { #[arg(default_value = ".")] path: PathBuf },
    /// Check sources for code that compiles on one OS but not another
    Check { #[arg(default_value = ".")] path: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let _ = (cli.color, cli.jobs);
    match cli.command {
        _ => {
            eprintln!("mietc: not implemented yet");
            ExitCode::from(2)
        }
    }
}
