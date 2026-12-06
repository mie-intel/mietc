//! Locating compilers and interpreters. mietc never installs them.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::platform::{Current, Platform};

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
    fn missing_tool_message() {
        let e = find("definitely-missing-tool", "compile solution.cpp", "cpp.compiler").unwrap_err();
        assert_eq!(e, "definitely-missing-tool not found — needed to compile solution.cpp; set cpp.compiler in mietc.yaml or add definitely-missing-tool to PATH");
    }
}
