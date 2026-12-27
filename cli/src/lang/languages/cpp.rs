use crate::lang::compile::{compiler, CompileError, Role};
use crate::project::config::ToolConfig;
use std::path::PathBuf;

pub(in crate::lang) fn command(cfg: &ToolConfig, name: &str, role: Role) -> Result<(PathBuf, Vec<String>), CompileError> {
    let path = compiler(&cfg.cpp.compiler, "cpp.compiler", name)?;
    let flags = match role {
        Role::Solution => &cfg.cpp.solution,
        Role::Scorer | Role::Communicator => &cfg.cpp.scorer,
        Role::Spec => &cfg.cpp.spec,
    };
    Ok((path, flags.flags.clone()))
}
