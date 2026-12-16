//! Linux (glibc). Process limits and measurement come from `unix.rs`.

use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use super::{unix, Platform};
use crate::judge::runner::{Exit, RunRequest, RunResult};

pub struct Linux;

/// Whether `dpkg -S <exe>` output says the file belongs to the mietc package.
fn deb_owned(dpkg_s_output: &str) -> bool {
    dpkg_s_output.lines().any(|l| l.starts_with("mietc:"))
}

impl Platform for Linux {
    const RELEASE_TARGET: &'static str = "x86_64-unknown-linux-gnu";
    const EXE_SUFFIX: &'static str = "";
    const DEFAULT_PYTHON: &'static str = "python3";
    const CRLF_OUTPUT: bool = false;

    fn default_cpp_compiler() -> String {
        "g++".into()
    }

    fn default_c_compiler() -> String {
        "gcc".into()
    }

    /// The runner raises RLIMIT_STACK instead.
    fn solution_link_flags(_memory_limit_mb: u64) -> Vec<String> {
        Vec::new()
    }

    fn prepare_generator(cmd: &mut Command) {
        unix::raise_stack_limit(cmd)
    }

    fn crash_signal(status: &ExitStatus) -> Option<i32> {
        unix::crash_signal(status)
    }

    fn is_broken_pipe(exit: Exit) -> bool {
        unix::is_broken_pipe(exit)
    }

    fn is_cpu_limit_exit(exit: Exit) -> bool {
        unix::is_cpu_limit_exit(exit)
    }

    fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, _watch_output: Option<&Path>) -> io::Result<RunResult> {
        unix::run(req, stdin, stdout, &unix::RunnerOs { limit_address_space: true, maxrss_per_kb: 1 })
    }

    fn installed_by_package_manager(exe: &Path) -> bool {
        Command::new("dpkg")
            .arg("-S")
            .arg(exe)
            .output()
            .map(|o| o.status.success() && deb_owned(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or(false)
    }

    fn make_executable(path: &Path) -> io::Result<()> {
        unix::make_executable(path)
    }

    fn private_temp_dir(prefix: &str) -> io::Result<tempfile::TempDir> {
        unix::private_temp_dir(prefix)
    }

    fn replace_exe(new: &Path, exe: &Path) -> io::Result<()> {
        unix::replace_exe(new, exe)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpkg_owner() {
        assert!(deb_owned("mietc: /usr/bin/mietc\n"));
        assert!(!deb_owned("dpkg-query: no path found matching pattern /tmp/x\n"));
        assert!(!deb_owned("other: /usr/bin/mietc\n"));
    }

    #[test]
    fn linux_uses_rlimit_stack_not_link_flags() {
        assert!(Linux::solution_link_flags(256).is_empty());
        assert!(Linux::is_broken_pipe(Exit::Signal(libc::SIGPIPE)));
        assert!(Linux::is_cpu_limit_exit(Exit::Signal(libc::SIGXCPU)));
    }
}
