//! Everything mietc does differently per operating system, behind one trait.
//!
//! The rest of mietc never checks the OS itself: it calls `Current::…`.
//! To support another OS, add `<os>.rs` implementing [`Platform`] and select it
//! below; the compiler lists anything missing. See README.md in this folder for
//! the parts outside Rust (tcframe's C++ OS layer, CI, release files).

use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use crate::judge::runner::{Exit, RunRequest, RunResult};

pub trait Platform {
    /// Rust target triple of the release build; the release's plain binary is
    /// named `mietc-<RELEASE_TARGET><EXE_SUFFIX>`.
    const RELEASE_TARGET: &'static str;
    /// Appended to compiled programs: "" or ".exe".
    const EXE_SUFFIX: &'static str;
    /// Default `python.command` in mietc.yaml.
    const DEFAULT_PYTHON: &'static str;
    /// Programs print CRLF here, so generated .out files are normalized to LF.
    const CRLF_OUTPUT: bool;

    /// Default `cpp.compiler` / `c.compiler` in mietc.yaml.
    fn default_cpp_compiler() -> String;
    fn default_c_compiler() -> String;
    /// Extra linker flags for solutions (e.g. a stack as big as the memory limit).
    fn solution_link_flags(memory_limit_mb: u64) -> Vec<String>;
    /// Prepare the command that runs the tcframe generator (e.g. raise the stack limit).
    fn prepare_generator(cmd: &mut Command);
    /// The signal that killed a process, where the OS has signals.
    fn crash_signal(status: &ExitStatus) -> Option<i32>;
    /// The program died writing to a closed pipe (an interactive judge that already decided).
    fn is_broken_pipe(exit: Exit) -> bool;
    /// The program was stopped by the OS CPU-time limit set by `run`.
    fn is_cpu_limit_exit(exit: Exit) -> bool;
    /// Run a program under the request's limits and measure what it used.
    /// `watch_output`: a file to keep under `runner::OUTPUT_LIMIT_BYTES`, when the OS cannot cap it.
    fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, watch_output: Option<&Path>) -> io::Result<RunResult>;
    /// Whether `exe` (the running mietc) was installed by the OS package manager.
    fn installed_by_package_manager(exe: &Path) -> bool;
    /// Mark a freshly written file as executable.
    fn make_executable(path: &Path) -> io::Result<()>;
    /// A new, randomly named temp folder that only the current user can enter.
    fn private_temp_dir(prefix: &str) -> io::Result<tempfile::TempDir>;
    /// Put the file `new` in place of the running executable `exe`.
    fn replace_exe(new: &Path, exe: &Path) -> io::Result<()>;
}

#[cfg(unix)]
mod unix;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub type Current = linux::Linux;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub type Current = macos::MacOs;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub type Current = windows::Windows;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
compile_error!("mietc does not support this OS yet: add cli/src/platform/<os>.rs, see cli/src/platform/README.md");
