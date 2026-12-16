//! Locating compilers and interpreters. mietc never installs them.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::project::config::PyCfg;
use crate::platform::{Current, Platform};

/// DOMjudge's default Python language runs PyPy.
pub const PYPY: &str = "pypy3";

/// Resolve `cmd` (a name on PATH or a path) to an executable.
/// `purpose` and `cfg_key` only shape the error message.
pub fn find(cmd: &str, purpose: &str, cfg_key: &str) -> Result<PathBuf, String> {
    let missing = || {
        format!("{cmd} not found — needed to {purpose}; set {cfg_key} in mietc.yaml or add {cmd} to PATH")
    };
    let candidates = |p: PathBuf| {
        let mut v = vec![p.clone()];
        if !Current::EXE_SUFFIX.is_empty() && p.extension().is_none() {
            v.push(p.with_extension(Current::EXE_SUFFIX.trim_start_matches('.')));
        }
        v
    };
    if cmd.contains('/') || cmd.contains('\\') {
        return candidates(PathBuf::from(cmd)).into_iter().find(|p| p.is_file()).ok_or_else(missing);
    }
    let path = std::env::var_os("PATH").ok_or_else(missing)?;
    std::env::split_paths(&path)
        .flat_map(|dir| candidates(dir.join(cmd)))
        .find(|p| p.is_file())
        .ok_or_else(missing)
}

/// Interpreter for Python solutions: `python.command` when set, else pypy3
/// (what DOMjudge runs), else the platform's CPython with a one-time warning.
pub fn python(cfg: &PyCfg, purpose: &str) -> Result<PathBuf, String> {
    pick_python(cfg.command.as_deref(), PYPY, purpose, || {
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::SeqCst) {
            eprintln!(
                "warning: {PYPY} not found, running Python with {}; DOMjudge runs {PYPY}, so times differ \
                 (install {PYPY}, or set python.command in mietc.yaml to silence this)",
                Current::DEFAULT_PYTHON
            );
        }
    })
}

fn pick_python(command: Option<&str>, pypy: &str, purpose: &str, on_fallback: impl FnOnce()) -> Result<PathBuf, String> {
    if let Some(cmd) = command {
        return find(cmd, purpose, "python.command");
    }
    if let Ok(p) = find(pypy, purpose, "python.command") {
        return Ok(p);
    }
    let p = find(Current::DEFAULT_PYTHON, purpose, "python.command")
        .map_err(|_| format!("neither {pypy} nor {} found — needed to {purpose}; set python.command in mietc.yaml or add {pypy} to PATH", Current::DEFAULT_PYTHON))?;
    on_fallback();
    Ok(p)
}

/// Interpreter for verifier.py, which DOMjudge never runs: `python.command`
/// when set, else the platform's CPython (verifiers may use CPython-only modules).
pub fn verifier_python(cfg: &PyCfg) -> Result<PathBuf, String> {
    find(cfg.command.as_deref().unwrap_or(Current::DEFAULT_PYTHON), "run verifier.py", "python.command")
}

/// First line of `<tool> --version`.
pub fn version(tool: &Path) -> Option<String> {
    let out = Command::new(tool).arg("--version").output().ok()?;
    let text = if out.stdout.is_empty() { out.stderr } else { out.stdout };
    String::from_utf8_lossy(&text).lines().next().map(|l| l.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sh_on_path() {
        if cfg!(unix) {
            assert!(find("sh", "x", "y").is_ok());
        }
    }

    #[test]
    fn python_prefers_explicit_command_then_pypy_then_cpython() {
        if !cfg!(unix) {
            return;
        }
        let mut fell_back = false;
        // An explicit command is used as is, with no fallback.
        assert!(pick_python(Some("sh"), "definitely-missing-pypy", "x", || fell_back = true).is_ok());
        let e = pick_python(Some("definitely-missing-py"), "sh", "x", || fell_back = true).unwrap_err();
        assert!(e.contains("definitely-missing-py not found"), "{e}");
        // Found pypy: no fallback.
        assert_eq!(pick_python(None, "sh", "x", || fell_back = true).unwrap(), find("sh", "x", "y").unwrap());
        assert!(!fell_back);
        // No pypy: CPython, and the caller is told.
        if find(Current::DEFAULT_PYTHON, "x", "y").is_ok() {
            pick_python(None, "definitely-missing-pypy", "x", || fell_back = true).unwrap();
            assert!(fell_back);
        }
    }

    #[test]
    fn missing_tool_message() {
        let e = find("definitely-missing-tool", "compile solution.cpp", "cpp.compiler").unwrap_err();
        assert_eq!(e, "definitely-missing-tool not found — needed to compile solution.cpp; set cpp.compiler in mietc.yaml or add definitely-missing-tool to PATH");
    }
}
