use crate::lang::compile::{CompileError, Compiled, Program};
use crate::lang::{toolchain, Language};
use crate::project::config::ToolConfig;
use std::path::Path;
use std::process::Command;

pub(in crate::lang) fn compile(src: &Path, name: &str, cfg: &ToolConfig) -> Result<Compiled, CompileError> {
    let python = toolchain::python(&cfg.python, &format!("run {name}")).map_err(CompileError::Tool)?;
    let python = python.to_string_lossy().to_string();
    // What DOMjudge's `python -m py_compile` checks, without writing __pycache__ next to the source.
    let check = "import sys; compile(open(sys.argv[1],'rb').read(), sys.argv[1], 'exec')";
    let out = Command::new(&python)
        .args(["-c", check])
        .arg(src)
        .output()
        .map_err(|e| CompileError::Tool(format!("{python}: {e}")))?;
    if !out.status.success() {
        return Err(CompileError::Failed {
            log: String::from_utf8_lossy(&out.stderr).to_string(),
        });
    }
    let argv = vec![python, src.to_string_lossy().to_string()];
    Ok(Compiled {
        program: Program {
            lang: Language::Python,
            argv,
        },
        fresh: true,
    })
}
