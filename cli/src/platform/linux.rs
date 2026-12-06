//! Linux: setrlimit in the child before exec, wait4 for resource usage.

use std::io;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitStatus, Stdio};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::Platform;
use crate::runner::{should_kill, Exit, Kill, RunRequest, RunResult, OUTPUT_LIMIT_BYTES};

pub struct Linux;

impl Platform for Linux {
    const RELEASE_TARGET: &'static str = "x86_64-unknown-linux-gnu";
    const EXE_SUFFIX: &'static str = "";
    const DEFAULT_PYTHON: &'static str = "python3";
    const CRLF_OUTPUT: bool = false;

    /// The runner raises RLIMIT_STACK instead.
    fn solution_link_flags(_memory_limit_mb: u64) -> Vec<String> {
        Vec::new()
    }

    /// tcframe runs the model solution under the inherited stack limit (often 8MB);
    /// judges allow far more, so deep recursion must not crash generation.
    fn prepare_generator(cmd: &mut Command) {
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

    fn crash_signal(status: &ExitStatus) -> Option<i32> {
        status.signal()
    }

    fn is_broken_pipe(exit: Exit) -> bool {
        exit == Exit::Signal(libc::SIGPIPE)
    }

    fn is_cpu_limit_exit(exit: Exit) -> bool {
        exit == Exit::Signal(libc::SIGXCPU)
    }

    fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, watch_output: Option<&Path>) -> io::Result<RunResult> {
        run(req, stdin, stdout, watch_output)
    }

    fn installed_by_package_manager(exe: &Path) -> bool {
        Command::new("dpkg")
            .arg("-S")
            .arg(exe)
            .output()
            .map(|o| o.status.success() && crate::update::deb_owned(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or(false)
    }

    fn make_executable(path: &Path) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
    }

    fn private_temp_dir(prefix: &str) -> io::Result<tempfile::TempDir> {
        use std::os::unix::fs::PermissionsExt;
        tempfile::Builder::new().prefix(prefix).permissions(std::fs::Permissions::from_mode(0o700)).tempdir()
    }

    /// Linux lets a running executable be replaced by rename.
    fn replace_exe(new: &Path, exe: &Path) -> io::Result<()> {
        std::fs::rename(new, exe)
    }
}

fn set_limit(resource: libc::__rlimit_resource_t, soft: u64, hard: u64) -> io::Result<()> {
    let lim = libc::rlimit { rlim_cur: soft as libc::rlim_t, rlim_max: hard as libc::rlim_t };
    if unsafe { libc::setrlimit(resource, &lim) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, _watch_output: Option<&Path>) -> io::Result<RunResult> {
    let cpu_s = req.time_limit_ms.div_ceil(1000) + 1;
    // Virtual memory gets headroom (runtimes reserve more than they touch);
    // MLE is judged on peak resident memory instead.
    let mem = (2 * req.memory_limit_mb + 64) * 1024 * 1024;
    let mut cmd = Command::new(&req.argv[0]);
    cmd.args(&req.argv[1..]).current_dir(&req.cwd).stdin(stdin).stdout(stdout).stderr(Stdio::null());
    unsafe {
        cmd.pre_exec(move || {
            set_limit(libc::RLIMIT_CPU, cpu_s, cpu_s + 1)?;
            set_limit(libc::RLIMIT_AS, mem, mem)?;
            set_limit(libc::RLIMIT_STACK, mem, mem)?;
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
        peak_mem_kb: usage.ru_maxrss as u64,
        exit,
        killed_by_wall,
        output_limit_exceeded: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_uses_rlimit_stack_not_link_flags() {
        assert!(Linux::solution_link_flags(256).is_empty());
        assert!(Linux::is_broken_pipe(Exit::Signal(libc::SIGPIPE)));
        assert!(Linux::is_cpu_limit_exit(Exit::Signal(libc::SIGXCPU)));
    }
}
