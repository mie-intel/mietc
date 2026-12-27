use crate::lang::compile::{compiler, CompileError, Role};
use crate::project::config::ToolConfig;
use std::path::PathBuf;

pub(in crate::lang) fn command(cfg: &ToolConfig, name: &str, role: Role) -> Result<(PathBuf, Vec<String>), CompileError> {
    if role != Role::Solution {
        return Err(CompileError::Tool(format!(
            "{name}: Rust is supported only for solutions"
        )));
    }
    let mut args = cfg.rust.solution.flags.clone();
    // Filenames may contain punctuation invalid in crate names.
    args.extend(["--crate-name".into(), "solution".into()]);
    Ok((compiler(&cfg.rust.compiler, "rust.compiler", name)?, args))
}
