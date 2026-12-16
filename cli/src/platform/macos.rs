//! macOS (Apple Silicon). Process limits and measurement come from `unix.rs`.
//! Differences from Linux: RLIMIT_AS is not enforced (memory is judged on peak
//! RSS after the run), ru_maxrss is in bytes, the hard stack limit is 64MB (so the
//! stack size is linked into solutions), and
//! `g++` is Apple clang (no <bits/stdc++.h>), so Homebrew's GCC is preferred.

use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use super::{unix, Platform};
use crate::judge::runner::{Exit, RunRequest, RunResult};

pub struct MacOs;

/// The newest Homebrew GCC on PATH (`<name>-14`, `<name>-13`, ...), else `name`.
fn homebrew_gcc(name: &str) -> String {
    (10..=20)
        .rev()
        .map(|v| format!("{name}-{v}"))
        .find(|c| crate::lang::toolchain::find(c, "", "").is_ok())
        .unwrap_or_else(|| name.to_string())
}

impl Platform for MacOs {
    const RELEASE_TARGET: &'static str = "aarch64-apple-darwin";
    const EXE_SUFFIX: &'static str = "";
    const DEFAULT_PYTHON: &'static str = "python3";
    const CRLF_OUTPUT: bool = false;

    fn default_cpp_compiler() -> String {
        homebrew_gcc("g++")
    }

    fn default_c_compiler() -> String {
        homebrew_gcc("gcc")
    }

    /// The hard RLIMIT_STACK is 64MB and cannot be raised, so, as on Windows, the
    /// main thread's stack size is linked into the solution: as big as the memory
    /// limit (capped at 512MB, the most the loader accepts).
    fn solution_link_flags(memory_limit_mb: u64) -> Vec<String> {
        vec![format!("-Wl,-stack_size,{:#x}", memory_limit_mb.min(512) * 1024 * 1024)]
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
        unix::run(req, stdin, stdout, &unix::RunnerOs { limit_address_space: false, maxrss_per_kb: 1024 })
    }

    /// No Homebrew formula yet.
    fn installed_by_package_manager(_exe: &Path) -> bool {
        false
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
    fn macos_links_a_stack_as_big_as_the_memory_limit() {
        assert_eq!(MacOs::solution_link_flags(256), ["-Wl,-stack_size,0x10000000"]);
        assert_eq!(MacOs::solution_link_flags(4096), ["-Wl,-stack_size,0x20000000"]);
    }
}
