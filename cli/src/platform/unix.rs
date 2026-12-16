//! Shared by the Unix platforms (Linux, macOS): setrlimit in the child before
//! exec, wait4 for resource usage, signals, rename-based self replacement.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::judge::runner::{should_kill, Exit, Kill, RunRequest, RunResult, OUTPUT_LIMIT_BYTES};

#[cfg(target_os = "linux")]
type Resource = libc::__rlimit_resource_t;
#[cfg(not(target_os = "linux"))]
type Resource = libc::c_int;

/// What differs between Unix runners.
pub struct RunnerOs {
    /// RLIMIT_AS is enforced (Linux) rather than ignored (macOS).
    pub limit_address_space: bool,
    /// `ru_maxrss` units per KB: 1 on Linux (KB), 1024 on macOS (bytes).
    pub maxrss_per_kb: u64,
}

fn hard_limit(resource: Resource) -> u64 {
    let mut lim: libc::rlimit = unsafe { std::mem::zeroed() };
    if unsafe { libc::getrlimit(resource, &mut lim) } != 0 {
        return u64::MAX;
    }
    lim.rlim_max as u64
}

fn set_limit(resource: Resource, soft: u64, hard: u64) -> io::Result<()> {
    let lim = libc::rlimit { rlim_cur: soft as libc::rlim_t, rlim_max: hard as libc::rlim_t };
    if unsafe { libc::setrlimit(resource, &lim) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, os: &RunnerOs) -> io::Result<RunResult> {
    let cpu_s = req.time_limit_ms.div_ceil(1000) + 1;
    // Virtual memory gets headroom (runtimes reserve more than they touch);
    // MLE is judged on peak resident memory instead.
    let mem = (2 * req.memory_limit_mb + 64) * 1024 * 1024;
    let address_space = os.limit_address_space && req.limit_address_space;
    // The hard stack limit may be below `mem` (macOS: 64MB) and cannot be raised.
    let stack = mem.min(hard_limit(libc::RLIMIT_STACK));
    let mut cmd = Command::new(&req.argv[0]);
    cmd.args(&req.argv[1..]).current_dir(&req.cwd).stdin(stdin).stdout(stdout).stderr(Stdio::null());
    unsafe {
        cmd.pre_exec(move || {
            set_limit(libc::RLIMIT_CPU, cpu_s, cpu_s + 1)?;
            if address_space {
                set_limit(libc::RLIMIT_AS, mem, mem)?;
            }
            set_limit(libc::RLIMIT_STACK, stack, stack)?;
            set_limit(libc::RLIMIT_FSIZE, OUTPUT_LIMIT_BYTES, OUTPUT_LIMIT_BYTES)?;
            Ok(())
        });
    }

    let start = Instant::now();
    let child = cmd.spawn()?;
    let pid = child.id() as libc::pid_t;
    let (done_tx, done_rx) = mpsc::channel::<()>();
    // Output size is capped by RLIMIT_FSIZE, so only the wall clock and the stop flag are watched.
    let watched = RunRequest { stop: req.stop.clone(), ..req.clone() };
    let watcher = std::thread::spawn(move || loop {
        if done_rx.recv_timeout(Duration::from_millis(20)).is_ok() {
            return false;
        }
        if let Some(why) = should_kill(&watched, start, None) {
            unsafe { libc::kill(pid, libc::SIGKILL) };
            return why == Kill::Wall;
        }
    });

    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    let wall_ms = start.elapsed().as_millis() as u64;
    let _ = done_tx.send(());
    let killed_by_wall = watcher.join().unwrap_or(false);
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }

    let st = std::process::ExitStatus::from_raw(status);
    let exit = match (st.code(), st.signal()) {
        (Some(c), _) => Exit::Code(c),
        (None, Some(s)) => Exit::Signal(s),
        _ => Exit::Code(-1),
    };
    let tv_ms = |t: libc::timeval| t.tv_sec as u64 * 1000 + t.tv_usec as u64 / 1000;
    Ok(RunResult {
        cpu_ms: tv_ms(usage.ru_utime) + tv_ms(usage.ru_stime),
        wall_ms,
        peak_mem_kb: usage.ru_maxrss as u64 / os.maxrss_per_kb,
        exit,
        killed_by_wall,
        output_limit_exceeded: false,
    })
}


/// tcframe runs the model solution under the inherited stack limit (often 8MB);
/// judges allow far more, so deep recursion must not crash generation.
pub fn raise_stack_limit(cmd: &mut Command) {
    unsafe {
        cmd.pre_exec(|| {
            let mut lim: libc::rlimit = std::mem::zeroed();
            if libc::getrlimit(libc::RLIMIT_STACK, &mut lim) == 0 {
                lim.rlim_cur = lim.rlim_max;
                libc::setrlimit(libc::RLIMIT_STACK, &lim);
            }
            Ok(())
        });
    }
}

pub fn crash_signal(status: &ExitStatus) -> Option<i32> {
    status.signal()
}

pub fn is_broken_pipe(exit: Exit) -> bool {
    exit == Exit::Signal(libc::SIGPIPE)
}

pub fn is_cpu_limit_exit(exit: Exit) -> bool {
    exit == Exit::Signal(libc::SIGXCPU)
}

pub fn make_executable(path: &Path) -> io::Result<()> {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

pub fn private_temp_dir(prefix: &str) -> io::Result<tempfile::TempDir> {
    tempfile::Builder::new().prefix(prefix).permissions(std::fs::Permissions::from_mode(0o700)).tempdir()
}

/// Unix lets a running executable be replaced by rename.
pub fn replace_exe(new: &Path, exe: &Path) -> io::Result<()> {
    std::fs::rename(new, exe)
}
