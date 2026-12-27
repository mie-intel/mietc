//! Interactive problems: the solution and the communicator talk through pipes.
//! tcframe protocol: `communicator <input>`; it prints AC or WA on stderr.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::lang::compile::Program;
use crate::lang::Language;
use crate::platform::{Current, Platform};
use crate::judge::runner::{self, Exit, RunRequest, RunResult};
use crate::judge::verdict::Verdict;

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

    // A thread owns the communicator. If it exits while the solution is still
    // running, it has decided: stop the solution. (On Linux SIGPIPE usually does
    // this; Windows has no SIGPIPE and the solution would spin until TLE.)
    let stop = Arc::new(AtomicBool::new(false));
    let solution_done = Arc::new(AtomicBool::new(false));
    let comm_thread = {
        let (stop, solution_done) = (stop.clone(), solution_done.clone());
        std::thread::spawn(move || {
            let mut deadline: Option<Instant> = None;
            loop {
                match comm.try_wait() {
                    Ok(Some(_)) | Err(_) => {
                        if !solution_done.load(Ordering::SeqCst) {
                            stop.store(true, Ordering::SeqCst);
                        }
                        return;
                    }
                    Ok(None) => {}
                }
                // The communicator gets EOF once the solution is gone; give it a moment.
                if solution_done.load(Ordering::SeqCst)
                    && Instant::now() > *deadline.get_or_insert_with(|| Instant::now() + Duration::from_secs(5))
                {
                    let _ = comm.kill();
                    let _ = comm.wait();
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        })
    };

    let req = RunRequest {
        argv: solution.argv.clone(),
        stdin: input.to_path_buf(),
        stdout: input.to_path_buf(),
        cwd: cwd.to_path_buf(),
        time_limit_ms,
        memory_limit_mb,
        limit_address_space: solution.lang != Language::Java,
        stop: Some(stop.clone()),
    };
    let run = runner::run_with_stdio(&req, to_solution, from_solution);
    solution_done.store(true, Ordering::SeqCst);
    let _ = comm_thread.join();
    let mut result = run.map_err(|e| format!("running solution: {e}"))?;
    let comm_stderr = err_reader.join().unwrap_or_default();
    let communicator_decided_first = stop.load(Ordering::SeqCst);

    // Writing to a communicator that already decided is not the solution's fault.
    if Current::is_broken_pipe(result.exit) {
        result.exit = Exit::Code(0);
    }
    if !communicator_decided_first {
        if let Some(v) = runner::classify(&result, &req) {
            return Ok((v, result));
        }
    }
    match comm_stderr.lines().next().map(str::trim) {
        Some("AC") => Ok((Verdict::Ac, result)),
        Some("WA") => Ok((Verdict::Wa, result)),
        other => Err(format!("communicator failed on {}: expected AC or WA on stderr, got {other:?}", input.display())),
    }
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
        let src = if rel.starts_with("programs/") {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(rel)
        } else {
            fixture(rel)
        };
        let out = dir.join(rel.replace(['/', '.'], "_") + Current::EXE_SUFFIX);
        assert!(std::process::Command::new(<crate::platform::Current as crate::platform::Platform>::default_cpp_compiler()).arg("-O2").arg(src).arg("-o").arg(&out).status().unwrap().success());
        Program { lang: Language::Cpp, argv: vec![out.to_string_lossy().to_string()] }
    }

    fn play(sol: &str, n: u32) -> (Verdict, RunResult) {
        let t = tempfile::tempdir().unwrap();
        let comm = build(t.path(), "communicator.cpp");
        let sol = build(t.path(), sol);
        let input = t.path().join("in");
        std::fs::write(&input, format!("1 10 {n}\n")).unwrap();
        run(&sol, &comm, &input, t.path(), 2000, 64).unwrap()
    }

    #[test]
    fn interactive_ac_and_wa() {
        assert_eq!(play("solutions/ac/binary_search.cpp", 7).0, Verdict::Ac);
        assert_eq!(play("solutions/wa/always_one.cpp", 7).0, Verdict::Wa);
    }

    /// After the communicator has decided, a solution that keeps writing into the
    /// closed pipe (Windows has no SIGPIPE) must get the communicator's verdict.
    #[test]
    fn communicator_verdict_wins_once_it_has_decided() {
        let (v, r) = play("programs/always_one_nosigpipe.cpp", 7);
        assert_eq!(v, Verdict::Wa, "{r:?}");
        assert!(r.wall_ms < 2000, "solution should be stopped soon after the communicator exits: {r:?}");
    }

    #[test]
    fn interactive_tle_solution() {
        let (v, r) = play("solutions/tle/spin_on_small.cpp", 9);
        assert_eq!(v, Verdict::Tle);
        assert!(r.wall_ms < 8000, "{r:?}");
    }
}
