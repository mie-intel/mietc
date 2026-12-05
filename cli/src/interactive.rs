//! Interactive problems: the solution and the communicator talk through pipes.
//! tcframe protocol: `communicator <input>`; it prints AC or WA on stderr.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::compile::Program;
use crate::runner::{self, Exit, RunRequest, RunResult};
use crate::verdict::Verdict;

pub fn run(
    solution: &Program,
    communicator: &Program,
    input: &Path,
    cwd: &Path,
    time_limit_ms: u64,
    memory_limit_mb: u64,
) -> Result<(Verdict, RunResult), String> {
    let mut comm = Command::new(&communicator.argv[0])
        .args(&communicator.argv[1..])
        .arg(input)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("starting communicator: {e}"))?;
    let to_solution = Stdio::from(comm.stdout.take().unwrap());
    let from_solution = Stdio::from(comm.stdin.take().unwrap());
    let mut comm_err = comm.stderr.take().unwrap();
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = comm_err.read_to_string(&mut s);
        s
    });

    let req = RunRequest {
        argv: solution.argv.clone(),
        stdin: input.to_path_buf(),
        stdout: input.to_path_buf(),
        cwd: cwd.to_path_buf(),
        time_limit_ms,
        memory_limit_mb,
    };
    let mut result = runner::run_with_stdio(&req, to_solution, from_solution).map_err(|e| format!("running solution: {e}"))?;

    // The communicator gets EOF once the solution is gone; give it a moment, then kill it.
    let deadline = Instant::now() + Duration::from_secs(5);
    while comm.try_wait().map_err(|e| e.to_string())?.is_none() {
        if Instant::now() > deadline {
            let _ = comm.kill();
            let _ = comm.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let comm_stderr = err_reader.join().unwrap_or_default();

    // Writing to a communicator that already decided is not the solution's fault.
    if is_broken_pipe(result.exit) {
        result.exit = Exit::Code(0);
    }
    if let Some(v) = runner::classify(&result, &req) {
        return Ok((v, result));
    }
    match comm_stderr.lines().next().map(str::trim) {
        Some("AC") => Ok((Verdict::Ac, result)),
        Some("WA") => Ok((Verdict::Wa, result)),
        other => Err(format!("communicator failed on {}: expected AC or WA on stderr, got {other:?}", input.display())),
    }
}

#[cfg(unix)]
fn is_broken_pipe(exit: Exit) -> bool {
    exit == Exit::Signal(libc::SIGPIPE)
}

#[cfg(windows)]
fn is_broken_pipe(_exit: Exit) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Language;
    use std::path::PathBuf;

    fn fixture(rel: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/interactive").join(rel)
    }

    fn build(dir: &Path, rel: &str) -> Program {
        let out = dir.join(rel.replace(['/', '.'], "_") + if cfg!(windows) { ".exe" } else { "" });
        assert!(std::process::Command::new("g++").arg("-O2").arg(fixture(rel)).arg("-o").arg(&out).status().unwrap().success());
        Program { lang: Language::Cpp, argv: vec![out.to_string_lossy().to_string()] }
    }

    fn play(sol: &str, n: u32) -> (Verdict, RunResult) {
        let t = tempfile::tempdir().unwrap();
        let comm = build(t.path(), "communicator.cpp");
        let sol = build(t.path(), sol);
        let input = t.path().join("in");
        std::fs::write(&input, format!("{n}\n")).unwrap();
        run(&sol, &comm, &input, t.path(), 2000, 64).unwrap()
    }

    #[test]
    fn interactive_ac_and_wa() {
        assert_eq!(play("solutions/ac/binary_search.cpp", 7).0, Verdict::Ac);
        assert_eq!(play("solutions/wa/always_one.cpp", 7).0, Verdict::Wa);
    }

    #[test]
    fn interactive_tle_solution() {
        let (v, r) = play("solutions/tle/spin_on_small.cpp", 9);
        assert_eq!(v, Verdict::Tle);
        assert!(r.wall_ms < 8000, "{r:?}");
    }
}
