//! Windows: a Job Object enforces CPU time and memory and reports usage.

use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::Instant;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    JOB_OBJECT_LIMIT_PROCESS_TIME,
};
use windows_sys::Win32::System::Threading::WaitForSingleObject;

use super::Platform;
use crate::judge::runner::{should_kill, Exit, Kill, RunRequest, RunResult};

/// Exit code Windows gives a process killed by JOB_OBJECT_LIMIT_PROCESS_TIME
/// (ERROR_NOT_ENOUGH_QUOTA).
const CPU_LIMIT_EXIT: i32 = 1816;

pub struct Windows;

impl Platform for Windows {
    const RELEASE_TARGET: &'static str = "x86_64-pc-windows-msvc";
    const EXE_SUFFIX: &'static str = ".exe";
    const DEFAULT_PYTHON: &'static str = "py";
    const CRLF_OUTPUT: bool = true;

    /// MinGW-w64 (e.g. w64devkit) on PATH.
    fn default_cpp_compiler() -> String {
        "g++".into()
    }

    fn default_c_compiler() -> String {
        "gcc".into()
    }

    /// Windows has no RLIMIT_STACK: the stack size is linked into the solution,
    /// as big as the memory limit, so recursion that passes on Linux does too.
    fn solution_link_flags(memory_limit_mb: u64) -> Vec<String> {
        vec![format!("-Wl,--stack={}", memory_limit_mb * 1024 * 1024)]
    }

    /// The solutions' stack comes from `solution_link_flags`.
    fn prepare_generator(_cmd: &mut Command) {}

    fn crash_signal(_status: &ExitStatus) -> Option<i32> {
        None
    }

    fn is_broken_pipe(_exit: Exit) -> bool {
        false
    }

    fn is_cpu_limit_exit(exit: Exit) -> bool {
        exit == Exit::Code(CPU_LIMIT_EXIT)
    }

    fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, watch_output: Option<&Path>) -> io::Result<RunResult> {
        run(req, stdin, stdout, watch_output)
    }

    fn installed_by_package_manager(_exe: &Path) -> bool {
        false
    }

    /// Any file can run as long as it ends in .exe.
    fn make_executable(_path: &Path) -> io::Result<()> {
        Ok(())
    }

    /// The user's temp folder is private to the user already.
    fn private_temp_dir(prefix: &str) -> io::Result<tempfile::TempDir> {
        tempfile::Builder::new().prefix(prefix).tempdir()
    }

    /// A running .exe cannot be overwritten, only moved aside: self_replace does that.
    fn replace_exe(new: &Path, _exe: &Path) -> io::Result<()> {
        self_replace::self_replace(new)
    }
}

struct Job(HANDLE);

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

fn run(req: &RunRequest, stdin: Stdio, stdout: Stdio, watch_output: Option<&Path>) -> io::Result<RunResult> {
    // No "has stopped working" dialog for crashing solutions (children inherit
    // the error mode); otherwise a crash waits for the wall limit and looks like TLE.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    let job = Job(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) });
    if job.0.is_null() {
        return Err(io::Error::last_os_error());
    }
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_PROCESS_MEMORY
            | JOB_OBJECT_LIMIT_PROCESS_TIME
            | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    // 100ns units. Same headroom policy as Unix: MLE is judged on peak usage.
    limits.BasicLimitInformation.PerProcessUserTimeLimit = ((req.time_limit_ms.div_ceil(1000) + 1) * 10_000_000) as i64;
    limits.ProcessMemoryLimit = ((2 * req.memory_limit_mb + 64) * 1024 * 1024) as usize;
    check(unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const _,
            std::mem::size_of_val(&limits) as u32,
        )
    })?;

    let start = Instant::now();
    let mut child = Command::new(&req.argv[0])
        .args(&req.argv[1..])
        .current_dir(&req.cwd)
        .stdin(stdin)
        .stdout(stdout)
        .stderr(Stdio::null())
        .spawn()?;
    // The child runs briefly before it joins the job; std offers no suspended spawn.
    let process = child.as_raw_handle() as HANDLE;
    if let Err(e) = check(unsafe { AssignProcessToJobObject(job.0, process) }) {
        let _ = child.kill();
        return Err(e);
    }

    // Windows has no file-size limit, so the output file is watched here too.
    let mut killed_by_wall = false;
    while unsafe { WaitForSingleObject(process, 20) } == WAIT_TIMEOUT {
        if let Some(why) = should_kill(req, start, watch_output) {
            killed_by_wall = why == Kill::Wall;
            unsafe { TerminateJobObject(job.0, 1) };
            break;
        }
    }
    let status = child.wait()?;
    let wall_ms = start.elapsed().as_millis() as u64;

    let mut acct: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
    check(unsafe {
        QueryInformationJobObject(
            job.0,
            JobObjectBasicAccountingInformation,
            &mut acct as *mut _ as *mut _,
            std::mem::size_of_val(&acct) as u32,
            std::ptr::null_mut(),
        )
    })?;
    let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    check(unsafe {
        QueryInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &mut ext as *mut _ as *mut _,
            std::mem::size_of_val(&ext) as u32,
            std::ptr::null_mut(),
        )
    })?;

    Ok(RunResult {
        cpu_ms: ((acct.TotalUserTime + acct.TotalKernelTime) / 10_000) as u64,
        wall_ms,
        peak_mem_kb: (ext.PeakProcessMemoryUsed / 1024) as u64,
        exit: Exit::Code(status.code().unwrap_or(-1)),
        killed_by_wall,
        output_limit_exceeded: false,
    })
}

#[cfg(test)]
mod platform_tests {
    use super::*;

    #[test]
    fn windows_links_a_stack_as_big_as_the_memory_limit() {
        assert_eq!(Windows::solution_link_flags(256), ["-Wl,--stack=268435456"]);
        assert!(!Windows::is_broken_pipe(Exit::Code(0)));
        assert!(Windows::is_cpu_limit_exit(Exit::Code(CPU_LIMIT_EXIT)));
    }
}
