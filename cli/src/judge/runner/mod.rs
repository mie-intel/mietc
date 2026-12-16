//! Running a program under time and memory limits, measuring what it used.

use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::platform::{Current, Platform};
use crate::judge::verdict::Verdict;

#[derive(Debug, Clone)]
pub struct RunRequest {
    pub argv: Vec<String>,
    pub stdin: PathBuf,
    pub stdout: PathBuf,
    pub cwd: PathBuf,
    pub time_limit_ms: u64,
    pub memory_limit_mb: u64,
    /// Cap virtual memory too (Unix RLIMIT_AS, with headroom). Off for the JVM,
    /// which reserves far more address space than it uses; MLE is judged on
    /// peak resident memory either way. Unix only: Windows limits committed
    /// memory, which the JVM keeps within the limit.
    #[cfg_attr(windows, allow(dead_code))]
    pub limit_address_space: bool,
    /// Set from another thread to kill the program early (interactive problems).
    pub stop: Option<Arc<AtomicBool>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Code(i32),
    /// Unix only: Windows has no signals.
    #[cfg_attr(windows, allow(dead_code))]
    Signal(i32),
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub cpu_ms: u64,
    /// Not shown anywhere yet; tests use it to check programs are stopped in time.
    #[cfg_attr(not(test), allow(dead_code))]
    pub wall_ms: u64,
    pub peak_mem_kb: u64,
    pub exit: Exit,
    pub killed_by_wall: bool,
    /// stdout reached OUTPUT_LIMIT_BYTES (always false for piped stdout).
    pub output_limit_exceeded: bool,
}

/// Cap on a program's output file, so a print loop cannot fill the disk.
pub const OUTPUT_LIMIT_BYTES: u64 = 256 * 1024 * 1024;

/// Wall-clock limit: catches programs that sleep or block instead of using CPU.
pub fn wall_limit_ms(time_limit_ms: u64) -> u64 {
    2 * time_limit_ms + 1000
}

/// Run with stdin/stdout redirected to the request's files.
pub fn run(req: &RunRequest) -> io::Result<RunResult> {
    let stdin = File::open(&req.stdin)?;
    let stdout = File::create(&req.stdout)?;
    let mut r = Current::run(req, Stdio::from(stdin), Stdio::from(stdout), Some(&req.stdout))?;
    r.output_limit_exceeded = std::fs::metadata(&req.stdout).map(|m| m.len() >= OUTPUT_LIMIT_BYTES)?;
    Ok(r)
}

/// Run with caller-provided stdio (pipes for interactive problems).
/// `req.stdin` / `req.stdout` are ignored.
pub fn run_with_stdio(req: &RunRequest, stdin: Stdio, stdout: Stdio) -> io::Result<RunResult> {
    Current::run(req, stdin, stdout, None)
}

/// Why a watched run should be killed now, if at all.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kill {
    Wall,
    Stop,
    Output,
}

/// Checked every few milliseconds while a program runs.
pub(crate) fn should_kill(req: &RunRequest, start: std::time::Instant, watch_output: Option<&std::path::Path>) -> Option<Kill> {
    if start.elapsed().as_millis() as u64 > wall_limit_ms(req.time_limit_ms) {
        return Some(Kill::Wall);
    }
    if req.stop.as_ref().is_some_and(|s| s.load(std::sync::atomic::Ordering::SeqCst)) {
        return Some(Kill::Stop);
    }
    if watch_output.is_some_and(|p| std::fs::metadata(p).is_ok_and(|m| m.len() >= OUTPUT_LIMIT_BYTES)) {
        return Some(Kill::Output);
    }
    None
}

/// The verdict decided by resources and exit status alone; None means the
/// program ran fine and its output must be scored.
pub fn classify(r: &RunResult, req: &RunRequest) -> Option<Verdict> {
    let limit_kb = req.memory_limit_mb * 1024;
    let crashed = r.exit != Exit::Code(0);
    // Memory first: a real judge stops the program at the memory limit, before
    // it can run out of time; here it runs on with headroom.
    if r.peak_mem_kb > limit_kb {
        Some(Verdict::Mle)
    } else if r.output_limit_exceeded {
        // A program printing without end: wrong output, whatever killed it.
        Some(Verdict::Wa)
    } else if r.killed_by_wall || r.cpu_ms > req.time_limit_ms || Current::is_cpu_limit_exit(r.exit) {
        Some(Verdict::Tle)
    } else if crashed && r.peak_mem_kb * 10 >= limit_kb * 9 {
        Some(Verdict::Mle)
    } else if crashed {
        Some(Verdict::Rte)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// Compile tests/fixtures/programs/<name>.cpp once per test into `dir`.
    fn program(dir: &Path, name: &str) -> String {
        let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/programs").join(format!("{name}.cpp"));
        let out = dir.join(format!("{name}{}", Current::EXE_SUFFIX));
        let st = std::process::Command::new(<crate::platform::Current as crate::platform::Platform>::default_cpp_compiler()).arg("-O2").arg(&src).arg("-o").arg(&out).status().unwrap();
        assert!(st.success());
        out.to_string_lossy().to_string()
    }

    fn req(dir: &Path, name: &str, tl: u64, ml: u64) -> RunRequest {
        std::fs::write(dir.join("in.txt"), "2 8\n").unwrap();
        RunRequest {
            argv: vec![program(dir, name)],
            stdin: dir.join("in.txt"),
            stdout: dir.join("out.txt"),
            cwd: dir.to_path_buf(),
            time_limit_ms: tl,
            memory_limit_mb: ml,
            limit_address_space: true,
            stop: None,
        }
    }

    #[test]
    fn ok_program_measured() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "ok", 1000, 256);
        let r = run(&q).unwrap();
        assert_eq!(classify(&r, &q), None, "{r:?}");
        assert_eq!(r.exit, Exit::Code(0));
        assert!(r.wall_ms < 1000);
        assert!(r.peak_mem_kb > 0);
        let out = std::fs::read_to_string(t.path().join("out.txt")).unwrap();
        assert_eq!(out.replace('\r', ""), "10\n");
    }

    #[test]
    fn busy_loop_is_tle() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "spin", 500, 256);
        let r = run(&q).unwrap();
        assert_eq!(classify(&r, &q), Some(Verdict::Tle), "{r:?}");
        assert!(r.wall_ms < 4000, "{r:?}");
    }

    #[test]
    fn sleeper_killed_by_wall() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "sleep60", 500, 256);
        let r = run(&q).unwrap();
        assert!(r.killed_by_wall, "{r:?}");
        assert!(r.wall_ms < 5000, "{r:?}");
        assert_eq!(classify(&r, &q), Some(Verdict::Tle));
    }

    #[test]
    fn abort_is_rte() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "abort", 1000, 256);
        let r = run(&q).unwrap();
        assert_eq!(classify(&r, &q), Some(Verdict::Rte), "{r:?}");
    }

    #[test]
    fn nonzero_exit_is_rte() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "exit7", 1000, 256);
        let r = run(&q).unwrap();
        assert_eq!(r.exit, Exit::Code(7));
        assert_eq!(classify(&r, &q), Some(Verdict::Rte));
    }

    #[test]
    fn big_alloc_is_mle() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "alloc512", 2000, 256);
        let r = run(&q).unwrap();
        assert_eq!(classify(&r, &q), Some(Verdict::Mle), "{r:?}");
    }

    #[test]
    fn memory_over_limit_wins_over_time() {
        let q = RunRequest {
            argv: vec![], stdin: PathBuf::new(), stdout: PathBuf::new(), cwd: PathBuf::new(),
            time_limit_ms: 1000, memory_limit_mb: 256, limit_address_space: true, stop: None,
        };
        let r = RunResult { cpu_ms: 1500, wall_ms: 1600, peak_mem_kb: 300 * 1024, exit: Exit::Code(0), killed_by_wall: false, output_limit_exceeded: false };
        assert_eq!(classify(&r, &q), Some(Verdict::Mle));
    }

    #[test]
    fn endless_output_is_cut_and_wa() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "spam", 5000, 256);
        let r = run(&q).unwrap();
        assert!(r.output_limit_exceeded, "{r:?}");
        assert_eq!(classify(&r, &q), Some(Verdict::Wa), "{r:?}");
        let size = std::fs::metadata(t.path().join("out.txt")).unwrap().len();
        // Linux stops writes exactly at the limit (RLIMIT_FSIZE); Windows polls the
        // file size every 20ms, so a fast writer gets a few MB past it.
        let slack = if cfg!(windows) { 64 << 20 } else { 64 << 10 };
        assert!(size <= OUTPUT_LIMIT_BYTES + slack, "{size}");
    }

    #[test]
    fn output_limit_wins_over_wall_kill() {
        // Windows cannot cap file size, so a print loop runs until the wall limit.
        let q = RunRequest {
            argv: vec![], stdin: PathBuf::new(), stdout: PathBuf::new(), cwd: PathBuf::new(),
            time_limit_ms: 1000, memory_limit_mb: 256, limit_address_space: true, stop: None,
        };
        let r = RunResult { cpu_ms: 2500, wall_ms: 3000, peak_mem_kb: 1024, exit: Exit::Code(1), killed_by_wall: true, output_limit_exceeded: true };
        assert_eq!(classify(&r, &q), Some(Verdict::Wa));
    }

    #[test]
    fn huge_output_does_not_hang() {
        let t = tempfile::tempdir().unwrap();
        let q = req(t.path(), "bigout", 5000, 256);
        let r = run(&q).unwrap();
        assert_eq!(classify(&r, &q), None, "{r:?}");
        // 50*1024 lines of 1025 bytes; Windows text mode adds a '\r' per line.
        let lines = 50 * 1024;
        let size = std::fs::metadata(t.path().join("out.txt")).unwrap().len();
        assert!(size == lines * 1025 || size == lines * 1026, "{size}");
    }
}
