//! Compiling sources into runnable programs, cached in `.mietc/build/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::project::assets;
use crate::lang::check;
use crate::project::config::ToolConfig;
use crate::lang::java;
use crate::lang::Language;
use crate::platform::{Current, Platform};
use crate::project::problem::Problem;
use crate::lang::toolchain;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Solution,
    Scorer,
    Communicator,
    Spec,
}

/// What to execute: a binary, or an interpreter plus script.
#[derive(Debug, Clone)]
pub struct Program {
    pub lang: Language,
    pub argv: Vec<String>,
}

#[derive(Debug)]
pub enum CompileError {
    /// The source does not compile; `log` is the compiler output.
    Failed { log: String },
    /// The portability checker found errors; the compiler was not run.
    Portability(Vec<check::Finding>),
    /// mietc could not run the compiler at all (missing tool, IO error).
    Tool(String),
}

pub struct Compiled {
    pub program: Program,
    /// false when the cached build was reused.
    pub fresh: bool,
}

/// Name of `src` relative to the problem folder, with '/' separators.
pub fn display_name(problem: &Problem, src: &Path) -> String {
    src.strip_prefix(&problem.dir).unwrap_or(src).to_string_lossy().replace('\\', "/")
}

fn exe(path: PathBuf) -> PathBuf {
    let mut s = path.into_os_string();
    s.push(Current::EXE_SUFFIX);
    PathBuf::from(s)
}

/// Forward-slash absolute path; valid on Windows too and safe inside a C string literal.
fn slash_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Windows fixes a program's stack size at link time (MinGW default: 1MB), so deep
/// recursion that passes on Linux would crash. Give solutions a stack as big as
/// the memory limit; on Unix the runner raises RLIMIT_STACK instead.
fn stack_flags(role: Role, memory_limit_mb: u64) -> Vec<String> {
    if role == Role::Solution { Current::solution_link_flags(memory_limit_mb) } else { Vec::new() }
}

pub fn compile(problem: &Problem, src: &Path, role: Role, cfg: &ToolConfig) -> Result<Compiled, CompileError> {
    let name = display_name(problem, src);
    let lang = Language::from_path(src).ok_or_else(|| CompileError::Tool(format!("{name}: unsupported language")))?;
    let errors: Vec<check::Finding> =
        check::scan(src, role, lang).into_iter().filter(|f| f.severity == check::Severity::Error).collect();
    if !errors.is_empty() {
        return Err(CompileError::Portability(errors));
    }
    let tool = |cmd: &str, key: &str| {
        toolchain::find(cmd, &format!("compile {name}"), key).map_err(CompileError::Tool)
    };

    if lang == Language::Python {
        let python = toolchain::python(&cfg.python, &format!("run {name}")).map_err(CompileError::Tool)?;
        let python = python.to_string_lossy().to_string();
        // What DOMjudge's `python -m py_compile` checks, without writing __pycache__ next to the source.
        let check = "import sys; compile(open(sys.argv[1],'rb').read(), sys.argv[1], 'exec')";
        let out = Command::new(&python).args(["-c", check]).arg(src).output()
            .map_err(|e| CompileError::Tool(format!("{python}: {e}")))?;
        if !out.status.success() {
            return Err(CompileError::Failed { log: String::from_utf8_lossy(&out.stderr).to_string() });
        }
        let argv = vec![python, src.to_string_lossy().to_string()];
        return Ok(Compiled { program: Program { lang, argv }, fresh: true });
    }

    if lang == Language::Java {
        return compile_java(problem, src, &name, cfg);
    }

    let (compiler, mut args): (PathBuf, Vec<String>) = match (lang, role) {
        (Language::C, _) => (tool(&cfg.c.compiler, "c.compiler")?, cfg.c.solution.flags.clone()),
        (Language::Cpp, Role::Solution) => (tool(&cfg.cpp.compiler, "cpp.compiler")?, cfg.cpp.solution.flags.clone()),
        (Language::Cpp, Role::Scorer | Role::Communicator) => {
            (tool(&cfg.cpp.compiler, "cpp.compiler")?, cfg.cpp.scorer.flags.clone())
        }
        (Language::Cpp, Role::Spec) => (tool(&cfg.cpp.compiler, "cpp.compiler")?, cfg.cpp.spec.flags.clone()),
        (Language::Python | Language::Java, _) => unreachable!(),
    };

    args.extend(stack_flags(role, problem.config.memory_limit_mb));

    let work = problem.work_dir().map_err(CompileError::Tool)?;
    let build = work.join("build");
    fs::create_dir_all(&build).map_err(|e| CompileError::Tool(e.to_string()))?;

    let mut input = src.to_path_buf();
    let output = if role == Role::Spec {
        let home = assets::tcframe_home().map_err(CompileError::Tool)?;
        args.push(format!("-D__TCFRAME_SPEC_FILE__=\"{}\"", slash_path(src)));
        args.push("-I".into());
        args.push(home.join("include").to_string_lossy().to_string());
        input = home.join("src/tcframe/runner.cpp");
        exe(build.join("runner"))
    } else {
        exe(build.join(name.replace(['/', '.'], "_")))
    };

    let mut hasher = Sha256::new();
    hasher.update(fs::read(src).map_err(|e| CompileError::Tool(format!("{name}: {e}")))?);
    hasher.update(compiler.to_string_lossy().as_bytes());
    for a in &args {
        hasher.update(a.as_bytes());
        hasher.update([0]);
    }
    let hash = format!("{:x}", hasher.finalize());
    let hash_file = PathBuf::from(format!("{}.hash", output.display()));
    let program = Program { lang, argv: vec![output.to_string_lossy().to_string()] };
    if output.is_file() && fs::read_to_string(&hash_file).ok().as_deref() == Some(hash.as_str()) {
        return Ok(Compiled { program, fresh: false });
    }

    let out = Command::new(&compiler)
        .arg(&input)
        .args(&args)
        .arg("-o")
        .arg(&output)
        .output()
        .map_err(|e| CompileError::Tool(format!("{}: {e}", compiler.display())))?;
    if !out.status.success() {
        let _ = fs::remove_file(&hash_file);
        let log = String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
        return Err(CompileError::Failed { log });
    }
    fs::write(&hash_file, hash).map_err(|e| CompileError::Tool(e.to_string()))?;
    Ok(Compiled { program, fresh: true })
}

/// javac into a folder of its own, then run the class with `main`, as DOMjudge does.
fn compile_java(problem: &Problem, src: &Path, name: &str, cfg: &ToolConfig) -> Result<Compiled, CompileError> {
    let javac = toolchain::find(&cfg.java.compiler, &format!("compile {name}"), "java.compiler").map_err(CompileError::Tool)?;
    let java = toolchain::find(&cfg.java.command, &format!("run {name}"), "java.command").map_err(CompileError::Tool)?;
    let jvm = java::jvm_flags(problem.config.memory_limit_mb).map_err(CompileError::Tool)?;
    let args = &cfg.java.solution.flags;

    let work = problem.work_dir().map_err(CompileError::Tool)?;
    let build = work.join("build");
    let classes = build.join(format!("{}_classes", name.replace(['/', '.'], "_")));
    fs::create_dir_all(&build).map_err(|e| CompileError::Tool(e.to_string()))?;

    let mut hasher = Sha256::new();
    hasher.update(fs::read(src).map_err(|e| CompileError::Tool(format!("{name}: {e}")))?);
    hasher.update(javac.to_string_lossy().as_bytes());
    for a in args {
        hasher.update(a.as_bytes());
        hasher.update([0]);
    }
    let hash = format!("{:x}", hasher.finalize());
    let hash_file = PathBuf::from(format!("{}.hash", classes.display()));
    let main_file = PathBuf::from(format!("{}.main", classes.display()));
    let program = |main: String| {
        let mut argv = vec![java.to_string_lossy().to_string()];
        argv.extend(jvm.iter().cloned());
        argv.extend(["-cp".into(), classes.to_string_lossy().to_string(), main]);
        Program { lang: Language::Java, argv }
    };
    if fs::read_to_string(&hash_file).ok().as_deref() == Some(hash.as_str()) {
        if let Ok(main) = fs::read_to_string(&main_file) {
            return Ok(Compiled { program: program(main), fresh: false });
        }
    }

    // Fresh folder: classes of an earlier version must not be picked as the entry point.
    let _ = fs::remove_file(&hash_file);
    let _ = fs::remove_dir_all(&classes);
    fs::create_dir_all(&classes).map_err(|e| CompileError::Tool(e.to_string()))?;
    let out = Command::new(&javac)
        .args(args)
        .arg("-d")
        .arg(&classes)
        .arg(src)
        .output()
        .map_err(|e| CompileError::Tool(format!("{}: {e}", javac.display())))?;
    if !out.status.success() {
        let log = String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
        return Err(CompileError::Failed { log });
    }
    let main = java::detect_main(&classes).map_err(|log| CompileError::Failed { log })?;
    fs::write(&main_file, &main).map_err(|e| CompileError::Tool(e.to_string()))?;
    fs::write(&hash_file, hash).map_err(|e| CompileError::Tool(e.to_string()))?;
    Ok(Compiled { program: program(main), fresh: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_solutions_get_stack_as_big_as_memory_limit() {
        assert_eq!(stack_flags(Role::Solution, 256), Current::solution_link_flags(256));
        assert!(stack_flags(Role::Scorer, 256).is_empty());
    }
}
