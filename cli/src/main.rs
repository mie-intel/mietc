mod commands;
mod judge;
mod lang;
mod platform;
mod project;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use commands::{gen, grade, init, skill, sync, update, verify};
use lang::{check, compile, toolchain};
use project::{assets, config, problem, template};
use util::output::{self, ColorChoice};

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
    /// Create a new problem folder (empty, or from a template with -t)
    Init {
        #[arg(required_unless_present = "list")]
        slug: Option<String>,
        /// Start from a complete example problem, downloaded from the mietc repo
        #[arg(short = 't', long)]
        template: Option<String>,
        /// List the available templates
        #[arg(long, conflicts_with_all = ["slug", "template"])]
        list: bool,
    },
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
    Config {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Write a default mietc.yaml (with comments) into PATH instead
        #[arg(long)]
        init: bool,
    },
    /// Check sources for code that compiles on one OS but not another
    Check { #[arg(default_value = ".")] path: PathBuf },
    /// Install the latest mietc release, or the given version
    Update {
        /// Version to install, e.g. 0.2.0 (default: the latest)
        version: Option<String>,
        /// Only show the installed and the available version
        #[arg(long)]
        check: bool,
    },
    /// The mietc skill for AI agents (Claude Code, Codex, ...): install or print it
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    /// Install the skill for this contest, this folder or every folder
    Install {
        /// The contest folder (the nearest mietc.yaml above, or the folder holding the problems)
        #[arg(long, group = "location")]
        contest: bool,
        /// The current folder only
        #[arg(long, group = "location")]
        here: bool,
        /// Your home folder: every folder on this machine
        #[arg(short = 'g', long, group = "location")]
        global: bool,
        /// Any folder
        #[arg(long, group = "location")]
        path: Option<PathBuf>,
        /// An agent to install for, as the skills CLI names it (repeatable; '*' for all):
        /// claude-code, codex, cursor, gemini-cli, github-copilot, opencode, universal.
        /// Default: the agents found on this machine
        #[arg(short = 'a', long = "agent", value_name = "AGENT")]
        agents: Vec<String>,
        /// Take the suggestions without asking
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Print the skill, every file, to paste into an agent
    Print,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("mietc: {e}");
            ExitCode::from(1)
        }
    }
}

struct Ctx {
    problem: problem::Problem,
    cfg: config::ToolConfig,
}

fn open(path: &std::path::Path, cli_jobs: Option<usize>) -> Result<Ctx, String> {
    let problem = problem::Problem::open(path)?;
    let cfg = config::load(&problem.dir, &config::CliOverrides { jobs: cli_jobs })?.config;
    Ok(Ctx { problem, cfg })
}

fn run(cli: Cli) -> Result<u8, String> {
    let painter = output::Painter::new(cli.color);
    match cli.command {
        Command::Compile { what, path } => cmd_compile(&open(&path, cli.jobs)?, &what),
        Command::Check { path } => cmd_check(&open(&path, cli.jobs)?),
        Command::Update { version, check } => update::run(version.as_deref(), check),
        Command::Skill { action: SkillAction::Print } => skill::print(),
        Command::Skill { action: SkillAction::Install { contest, here, global, path, agents, yes } } => {
            let location = match (contest, here, global, path) {
                (true, ..) => skill::Location::Contest,
                (_, true, ..) => skill::Location::Here,
                (_, _, true, _) => skill::Location::Global,
                (_, _, _, Some(p)) => skill::Location::Path(p),
                _ => skill::Location::Ask,
            };
            skill::install(location, &agents, yes)
        }
        Command::GradeAlt { path, full } => {
            let ctx = open(&path, cli.jobs)?;
            grade::grade_alt(&ctx.problem, &ctx.cfg, &painter, full)
        }
        Command::Grade { solution, path, full: _ } => {
            let ctx = open(&path, cli.jobs)?;
            grade::grade_one(&ctx.problem, &ctx.cfg, &painter, solution.as_deref())
        }
        Command::Init { slug, template, list } => {
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            let src = template::Source::from_env();
            match (slug, template) {
                _ if list => init::list(&src)?,
                (Some(slug), Some(name)) => init::init_template(&cwd, &slug, &name, &src)?,
                (Some(slug), None) => init::init(&cwd, &slug)?,
                (None, _) => unreachable!("clap requires a slug unless --list"),
            }
            Ok(0)
        }
        Command::Verify { path } => {
            let ctx = open(&path, cli.jobs)?;
            verify::verify(&ctx.problem, &ctx.cfg, &painter)
        }
        Command::Config { path, init: true } => {
            init::write_config(&path)?;
            Ok(0)
        }
        Command::Config { path, init: false } => cmd_config(&path, cli.jobs),
        Command::Sync { path } => sync::sync(&problem::Problem::open(&path)?),
        Command::Gen { path } => {
            let ctx = open(&path, cli.jobs)?;
            gen::ensure_generated(&ctx.problem, &ctx.cfg, false)?;
            Ok(0)
        }
    }
}

/// Sources selected by `mietc compile <what>`, with their roles.
fn compile_targets(ctx: &Ctx, what: &str) -> Result<Vec<(std::path::PathBuf, compile::Role)>, String> {
    use compile::Role;
    let p = &ctx.problem;
    let mut t = Vec::new();
    let all = what == "all";
    if all || what == "spec" {
        t.push((p.dir.join("spec.cpp"), Role::Spec));
    }
    if all || what == "solution" {
        t.push((p.model_solution()?, Role::Solution));
    }
    if all || what == "scorer" {
        t.extend(p.scorer().map(|s| (s, Role::Scorer)));
    }
    if all || what == "communicator" {
        t.extend(p.communicator().map(|s| (s, Role::Communicator)));
    }
    if all || what == "solutions" {
        t.extend(p.alt_solutions().into_iter().map(|s| (s.path, Role::Solution)));
    }
    if t.is_empty() && !["scorer", "communicator", "solutions"].contains(&what) {
        return Err(format!("unknown compile target '{what}' (all|spec|solution|scorer|communicator|solutions)"));
    }
    Ok(t)
}

fn cmd_compile(ctx: &Ctx, what: &str) -> Result<u8, String> {
    let mut failed = false;
    for (src, role) in compile_targets(ctx, what)? {
        let name = compile::display_name(&ctx.problem, &src);
        let start = std::time::Instant::now();
        match compile::compile(&ctx.problem, &src, role, &ctx.cfg) {
            Ok(c) if c.fresh => println!("compiled {name} ({:.1}s)", start.elapsed().as_secs_f64()),
            Ok(_) => println!("up to date {name}"),
            Err(compile::CompileError::Failed { log }) => {
                failed = true;
                eprintln!("compile error: {name}\n{log}");
            }
            Err(compile::CompileError::Portability(findings)) => {
                failed = true;
                eprintln!("compile error (portability): {name}");
                for f in findings {
                    eprintln!("  {}", f.render(&ctx.problem.dir));
                }
            }
            Err(compile::CompileError::Tool(e)) => return Err(e),
        }
    }
    Ok(if failed { 1 } else { 0 })
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

fn cmd_check(ctx: &Ctx) -> Result<u8, String> {
    let mut sources = compile_targets(ctx, "all")?;
    let verifier = ctx.problem.dir.join("verifier.py");
    if verifier.is_file() {
        sources.push((verifier, compile::Role::Solution));
    }
    let (mut errors, mut warnings) = (0, 0);
    for (src, role) in sources {
        let Some(lang) = lang::Language::from_path(&src) else { continue };
        for f in check::scan(&src, role, lang) {
            match f.severity {
                check::Severity::Error => errors += 1,
                check::Severity::Warning if ctx.cfg.check.warnings => warnings += 1,
                check::Severity::Warning => continue,
            }
            println!("{}", f.render(&ctx.problem.dir));
        }
    }
    println!("{}, {}", plural(errors, "error"), plural(warnings, "warning"));
    Ok(if errors > 0 { 1 } else { 0 })
}

fn cmd_config(path: &std::path::Path, jobs: Option<usize>) -> Result<u8, String> {
    let loaded = config::load(path, &config::CliOverrides { jobs })?;
    let c = &loaded.config;
    println!("config files (later wins):");
    if loaded.sources.is_empty() {
        println!("  (none, built-in defaults)");
    }
    for s in &loaded.sources {
        println!("  {}", s.display());
    }
    let list = |f: &[String]| format!("[{}]", f.join(", "));
    println!("cpp:\n  compiler: {}", c.cpp.compiler);
    println!("  solution:\n    flags: {}", list(&c.cpp.solution.flags));
    println!("  scorer:\n    flags: {}", list(&c.cpp.scorer.flags));
    println!("  spec:\n    flags: {}", list(&c.cpp.spec.flags));
    println!("c:\n  compiler: {}\n  solution:\n    flags: {}", c.c.compiler, list(&c.c.solution.flags));
    let python = c.python.command.clone().unwrap_or_else(|| format!("auto ({}, else {})", toolchain::PYPY, platform_python()));
    println!("python:\n  command: {python}\n  time_multiplier: {}", c.python.time_multiplier);
    println!("rust:\n  compiler: {}", c.rust.compiler);
    println!("  solution:\n    flags: {}\n  time_multiplier: {}", list(&c.rust.solution.flags), c.rust.time_multiplier);
    println!("java:\n  compiler: {}\n  command: {}", c.java.compiler, c.java.command);
    println!("  solution:\n    flags: {}\n  time_multiplier: {}", list(&c.java.solution.flags), c.java.time_multiplier);
    println!("grade:\n  jobs: {}", c.grade.jobs);
    println!("check:\n  warnings: {}", c.check.warnings);
    println!("tools:");
    for (cmd, key) in [(&c.cpp.compiler, "cpp.compiler"), (&c.c.compiler, "c.compiler"), (&c.rust.compiler, "rust.compiler"), (&c.java.compiler, "java.compiler"), (&c.java.command, "java.command")] {
        match toolchain::find(cmd, "run mietc", key) {
            Ok(p) => println!("  {key}: {} ({})", p.display(), toolchain::version(&p).unwrap_or_default()),
            Err(_) => println!("  {key}: {cmd} not found"),
        }
    }
    match toolchain::python(&c.python, "run Python solutions") {
        Ok(p) => println!("  python.command: {} ({})", p.display(), toolchain::version(&p).unwrap_or_default()),
        Err(e) => println!("  python.command: {e}"),
    }
    println!("tcframe headers: {}", assets::tcframe_home()?.join("include").display());
    Ok(0)
}

fn platform_python() -> &'static str {
    use platform::Platform;
    <platform::Current as Platform>::DEFAULT_PYTHON
}
