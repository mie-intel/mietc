//! `mietc gen`: build the tcframe runner from spec.cpp and generate tc/.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use crate::compile::{self, CompileError, Program, Role};
use crate::config::ToolConfig;
use crate::problem::Problem;
use crate::runner::{self, RunRequest};
use crate::scoring;
use crate::verdict::Verdict;

#[derive(Debug, Clone)]
pub struct TestCase {
    pub name: String,
    pub input: PathBuf,
    pub output: PathBuf,
}

#[derive(Debug, Clone)]
pub struct TestSet {
    /// Samples first, then the rest; each part in natural order.
    pub cases: Vec<TestCase>,
}

/// Compare strings treating digit runs as numbers ("x_2" < "x_10").
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(s: &str) -> Vec<(bool, &str)> {
        let mut out = Vec::new();
        let mut start = 0;
        let b = s.as_bytes();
        for i in 1..=b.len() {
            if i == b.len() || b[i].is_ascii_digit() != b[start].is_ascii_digit() {
                out.push((b[start].is_ascii_digit(), &s[start..i]));
                start = i;
            }
        }
        out
    }
    let (ca, cb) = (chunks(a), chunks(b));
    for ((da, xa), (db, xb)) in ca.iter().zip(cb.iter()) {
        let ord = if *da && *db {
            xa.trim_start_matches('0').len().cmp(&xb.trim_start_matches('0').len()).then(xa.cmp(xb))
        } else {
            xa.cmp(xb)
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    ca.len().cmp(&cb.len())
}

/// Compile a source needed for generation; any failure is a generation error.
pub fn build(problem: &Problem, src: &Path, role: Role, cfg: &ToolConfig) -> Result<Program, String> {
    let name = compile::display_name(problem, src);
    match compile::compile(problem, src, role, cfg) {
        Ok(c) => Ok(c.program),
        Err(CompileError::Failed { log }) => Err(format!("compile error: {name}\n{log}")),
        Err(CompileError::Portability(f)) => Err(format!(
            "compile error (portability): {name}\n{}",
            f.iter().map(|f| format!("  {}", f.render(&problem.dir))).collect::<Vec<_>>().join("\n")
        )),
        Err(CompileError::Tool(e)) => Err(e),
    }
}

/// The problem's scorer.cpp, or mietc's built-in token-compare scorer when it has none.
pub fn scorer_program(problem: &Problem, cfg: &ToolConfig) -> Result<Program, String> {
    let src = match problem.scorer() {
        Some(s) => s,
        None => {
            let p = problem.work_dir()?.join("default_scorer.cpp");
            if fs::read_to_string(&p).ok().as_deref() != Some(crate::assets::DEFAULT_SCORER_CPP) {
                fs::write(&p, crate::assets::DEFAULT_SCORER_CPP).map_err(|e| e.to_string())?;
            }
            p
        }
    };
    build(problem, &src, Role::Scorer, cfg)
}

fn quote(s: &str) -> String {
    format!("\"{s}\"")
}

fn gen_hash(problem: &Problem, sources: &[&Path]) -> Result<String, String> {
    let mut h = Sha256::new();
    h.update(env!("CARGO_PKG_VERSION"));
    for s in sources {
        h.update(fs::read(s).map_err(|e| format!("{}: {e}", s.display()))?);
        h.update([0]);
    }
    h.update(fs::read(problem.dir.join("config.json")).unwrap_or_default());
    Ok(format!("{:x}", h.finalize()))
}

/// Generate tc/ unless it is up to date with spec, model solution and scorer.
/// tcframe's log is read as it runs and reprinted as one mietc line per test case.
pub fn ensure_generated(problem: &Problem, cfg: &ToolConfig, force: bool) -> Result<TestSet, String> {
    let spec = problem.dir.join("spec.cpp");
    let model = problem.model_solution()?;
    let checker = if problem.is_interactive() { problem.communicator() } else { problem.scorer() };
    let mut sources: Vec<&Path> = vec![&spec, &model];
    sources.extend(checker.as_deref());
    let hash = gen_hash(problem, &sources)?;
    let hash_file = problem.work_dir()?.join("gen.hash");
    let tc = problem.dir.join("tc");

    let fresh = !force && tc.is_dir() && fs::read_to_string(&hash_file).ok().as_deref() == Some(hash.as_str());
    if fresh {
        println!("tc/ up to date");
    } else {
        let _ = fs::remove_file(&hash_file);
        let runner = build(problem, &spec, Role::Spec, cfg)?;
        let solution = build(problem, &model, Role::Solution, cfg)?;
        let mut cmd = Command::new(&runner.argv[0]);
        cmd.current_dir(&problem.dir);
        cmd.arg(format!("--solution={}", solution.argv.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")));
        if problem.is_interactive() {
            if let Some(c) = &checker {
                let prog = build(problem, c, Role::Communicator, cfg)?;
                cmd.arg(format!("--communicator={}", quote(&prog.argv[0])));
            }
        } else {
            let prog = scorer_program(problem, cfg)?;
            cmd.arg(format!("--scorer={}", quote(&prog.argv[0])));
        }
        raise_stack_limit(&mut cmd);
        // tcframe's log is collected and reprinted in mietc's format once it finishes.
        cmd.stderr(Stdio::inherit());
        let out = cmd.output().map_err(|e| format!("running tcframe runner: {e}"))?;
        let log = GenLog::parse(&String::from_utf8_lossy(&out.stdout));
        for line in log.render() {
            println!("{line}");
        }
        let status = out.status;
        if !status.success() {
            #[cfg(unix)]
            if let Some(sig) = std::os::unix::process::ExitStatusExt::signal(&status) {
                return Err(format!("generation failed: tcframe runner crashed (signal {sig})"));
            }
            return Err(format!("generation failed ({} of {} test cases)", log.failed, log.total));
        }
        if cfg!(windows) {
            normalize_line_endings(&tc)?;
        }
        fs::write(&hash_file, &hash).map_err(|e| e.to_string())?;
    }
    if !problem.is_interactive() {
        check_samples(problem, cfg)?;
    }
    let set = test_set(&tc)?;
    if !fresh {
        println!("tc/ generated ({} test cases)", set.cases.len());
    }
    Ok(set)
}

/// One line of tcframe's generation log, as mietc shows it.
enum GenLine {
    Case { name: String, ok: bool },
    /// A failure detail, already re-indented under its test case.
    Detail(String),
    /// A line mietc does not recognise, shown unchanged.
    Other(String),
}

/// tcframe's generation log turned into mietc's: `name  ok` / `name  FAILED` per
/// test case, failure details indented under it, banners and headings dropped.
struct GenLog {
    lines: Vec<GenLine>,
    total: usize,
    failed: usize,
}

impl GenLog {
    fn parse(text: &str) -> GenLog {
        let mut lines = Vec::new();
        let mut in_failure = false;
        'next: for line in text.lines() {
            let t = line.trim();
            if t.is_empty()
                || t.starts_with("Generating test cases")
                || t.starts_with("Generation finished")
                || (t.starts_with("[ ") && t.ends_with(" ]"))
            {
                continue;
            }
            // "  <name>: OK" / "  <name>: FAILED" (also "Combining test cases into ...: OK").
            if !line.starts_with("    ") {
                for (suffix, ok) in [(": OK", true), (": FAILED", false)] {
                    if let Some(name) = t.strip_suffix(suffix) {
                        in_failure = !ok;
                        if name.starts_with("Combining test cases") {
                            if !ok {
                                lines.push(GenLine::Other(name.to_string()));
                            }
                        } else {
                            lines.push(GenLine::Case { name: name.to_string(), ok });
                        }
                        continue 'next;
                    }
                }
            }
            if in_failure && line.starts_with("    ") {
                if t != "Reasons:" {
                    let detail = line[4..].strip_prefix("Description: ").unwrap_or(&line[4..]);
                    lines.push(GenLine::Detail(format!("  {detail}")));
                }
                continue;
            }
            lines.push(GenLine::Other(line.to_string()));
        }
        let cases = lines.iter().filter_map(|l| match l {
            GenLine::Case { ok, .. } => Some(*ok),
            _ => None,
        });
        let (total, failed) = cases.fold((0, 0), |(t, f), ok| (t + 1, f + usize::from(!ok)));
        GenLog { lines, total, failed }
    }

    fn render(&self) -> Vec<String> {
        let width = self
            .lines
            .iter()
            .filter_map(|l| match l {
                GenLine::Case { name, .. } => Some(name.len()),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        self.lines
            .iter()
            .map(|l| match l {
                GenLine::Case { name, ok } => {
                    format!("{name:<width$}  {}", if *ok { "ok" } else { "FAILED" })
                }
                GenLine::Detail(s) | GenLine::Other(s) => s.clone(),
            })
            .collect()
    }
}

/// samples/sample_i.{in,out} must exist and match the model solution, judged by the scorer.
fn check_samples(problem: &Problem, cfg: &ToolConfig) -> Result<(), String> {
    let model = build(problem, &problem.model_solution()?, Role::Solution, cfg)?;
    let scorer = Some(scorer_program(problem, cfg)?);
    let work = problem.work_dir()?;
    for i in 1..=problem.config.sample_cases {
        let input = problem.dir.join(format!("samples/sample_{i}.in"));
        let expected = problem.dir.join(format!("samples/sample_{i}.out"));
        for f in [&input, &expected] {
            if !f.is_file() {
                return Err(format!("{} is missing", compile::display_name(problem, f)));
            }
        }
        let got = work.join(format!("sample_{i}.out"));
        let req = RunRequest {
            argv: model.argv.clone(),
            stdin: input.clone(),
            stdout: got.clone(),
            cwd: work.clone(),
            time_limit_ms: problem.config.time_limit_ms,
            memory_limit_mb: problem.config.memory_limit_mb,
            stop: None,
        };
        let r = runner::run(&req).map_err(|e| format!("running model solution: {e}"))?;
        let verdict = match runner::classify(&r, &req) {
            Some(v) => v,
            None => scoring::score(scorer.as_ref(), &input, &expected, &got, &work)?,
        };
        if verdict != Verdict::Ac {
            return Err(format!(
                "samples/sample_{i}.out does not match model solution output ({})",
                verdict.short()
            ));
        }
    }
    Ok(())
}

/// tcframe runs the model solution under the inherited stack limit (often 8MB);
/// judges allow far more, so deep recursion must not crash generation.
#[cfg(unix)]
fn raise_stack_limit(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    unsafe {
        cmd.pre_exec(|| {
            let mut lim: libc::rlimit = std::mem::zeroed();
            if libc::getrlimit(libc::RLIMIT_STACK, &mut lim) == 0 {
                lim.rlim_cur = lim.rlim_max;
                libc::setrlimit(libc::RLIMIT_STACK, &lim);
            }
            Ok(())
        });
    }
}

/// On Windows the stack size is linked into the solution (see compile::stack_flags).
#[cfg(windows)]
fn raise_stack_limit(_cmd: &mut Command) {}

/// Solutions print CRLF on Windows; test data must be LF everywhere.
fn normalize_line_endings(tc: &Path) -> Result<(), String> {
    for e in fs::read_dir(tc).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "out") {
            let bytes = fs::read(&p).map_err(|e| e.to_string())?;
            if bytes.contains(&b'\r') {
                let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
                fs::write(&p, text).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

pub fn test_set(tc: &Path) -> Result<TestSet, String> {
    let mut cases = Vec::new();
    for e in fs::read_dir(tc).map_err(|e| format!("{}: {e}", tc.display()))?.flatten() {
        let input = e.path();
        if input.extension().is_some_and(|x| x == "in") {
            let name = input.file_stem().unwrap().to_string_lossy().to_string();
            let output = input.with_extension("out");
            cases.push(TestCase { name, input, output });
        }
    }
    let is_sample = |c: &TestCase| c.name.contains("_sample_");
    cases.sort_by(|a, b| is_sample(b).cmp(&is_sample(a)).then_with(|| natural_cmp(&a.name, &b.name)));
    Ok(TestSet { cases })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gen_log_reprints_tcframe_output() {
        let tcframe = "Generating test cases...\n\n[ SAMPLE TEST CASES ]\n  p_sample_1: OK\n\n\
[ OFFICIAL TEST CASES ]\n  p_1: FAILED\n    Description: A = 0\n    Reasons:\n    * Does not satisfy constraints, on:\n      - 1 <= A\n\
  p_2: OK\n\nGeneration finished. Some test cases FAILED.";
        let log = GenLog::parse(tcframe);
        assert_eq!(
            log.render(),
            [
                "p_sample_1  ok",
                "p_1         FAILED",
                "  A = 0",
                "  * Does not satisfy constraints, on:",
                "    - 1 <= A",
                "p_2         ok",
            ]
        );
        assert_eq!((log.total, log.failed), (3, 1));
    }

    #[test]
    fn natural_sort() {
        let mut v = vec!["p_1_10", "p_sample_2", "p_1_2", "p_sample_1", "p_1_1"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["p_1_1", "p_1_2", "p_1_10", "p_sample_1", "p_sample_2"]);
    }
}
