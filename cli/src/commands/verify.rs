//! `mietc verify`: run verifier.py on every sample and test input.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::lang::compile;
use crate::project::config::ToolConfig;
use crate::commands::gen;
use crate::util::output::Painter;
use crate::project::problem::Problem;
use crate::lang::toolchain;

pub fn verify(problem: &Problem, cfg: &ToolConfig, p: &Painter) -> Result<u8, String> {
    let verifier = problem.dir.join("verifier.py");
    if !verifier.is_file() {
        return Err("verifier.py not found".into());
    }
    let python = toolchain::verifier_python(&cfg.python)?;

    let mut failed = false;
    let mut samples: Vec<PathBuf> = std::fs::read_dir(problem.dir.join("samples"))
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "in")).collect())
        .unwrap_or_default();
    samples.sort_by(|a, b| gen::natural_cmp(&a.to_string_lossy(), &b.to_string_lossy()));
    if samples.len() != problem.config.sample_cases as usize {
        failed = true;
        println!("{}", p.error(&format!(
            "config.json says sample_cases={} but samples/ has {}",
            problem.config.sample_cases,
            samples.len()
        )));
    }
    let tests = gen::ensure_generated(problem, cfg, false)?;

    for input in samples.iter().chain(tests.cases.iter().map(|c| &c.input)) {
        let name = compile::display_name(problem, input);
        let stdin = File::open(input).map_err(|e| format!("{name}: {e}"))?;
        let out = Command::new(&python)
            .arg(&verifier)
            .current_dir(&problem.dir)
            .stdin(stdin)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("running verifier.py: {e}"))?;
        if out.status.success() {
            println!("{} {name}", p.status_ok());
        } else {
            failed = true;
            println!("{} {name}", p.error("FAIL"));
            for line in String::from_utf8_lossy(&out.stderr).lines() {
                println!("    {line}");
            }
        }
    }
    Ok(if failed { 1 } else { 0 })
}
