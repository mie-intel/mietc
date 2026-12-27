use crate::lang::compile::{compiler, CompileError};
use crate::project::config::ToolConfig;
use std::path::PathBuf;

pub(in crate::lang) fn command(cfg: &ToolConfig, name: &str) -> Result<(PathBuf, Vec<String>), CompileError> {
    let path = compiler(&cfg.c.compiler, "c.compiler", name)?;
    Ok((path, cfg.c.solution.flags.clone()))
}
