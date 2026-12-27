//! `mietc grade` and `mietc grade-alt`: run solutions on tc/ with limits and timings.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::lang::check;
use crate::lang::compile::{self, CompileError, Program, Role};
use crate::project::config::ToolConfig;
use crate::commands::gen::{self, TestSet};
use crate::judge::interactive;
use crate::lang::Language;
use crate::util::output::{Painter, Table};
use crate::project::problem::Problem;
use crate::judge::runner::{self, RunRequest};
use crate::judge::scoring;
use crate::judge::verdict::{self, Expected, ExpectedSource, Verdict};

pub struct SolutionSpec {
    pub rel_name: String,
    pub path: PathBuf,
    pub expected: Expected,
    pub source: ExpectedSource,
}

pub struct CaseReport {
    pub name: String,
    pub verdict: Verdict,
    pub cpu_ms: u64,
    pub mem_kb: u64,
}

pub struct SolutionReport {
    pub verdict: Verdict,
    /// Portability errors made this a CE.
    pub portability: bool,
    pub failed_case: Option<String>,
    pub max_cpu_ms: u64,
    pub max_mem_kb: u64,
    pub per_case: Vec<CaseReport>,
}

impl SolutionReport {
    fn ce(portability: bool) -> SolutionReport {
        SolutionReport { verdict: Verdict::Ce, portability, failed_case: None, max_cpu_ms: 0, max_mem_kb: 0, per_case: Vec::new() }
    }

    /// "AC", "WA on aplusb_1_2", "CE (portability)".
    pub fn got(&self) -> String {
        match (&self.failed_case, self.portability) {
            (_, true) => "CE (portability)".into(),
            (Some(c), _) => format!("{} on {c}", self.verdict.short()),
            (None, _) => self.verdict.short().into(),
        }
    }
}

/// Everything shared by all solutions of one grading run.
pub struct Judge<'a> {
    pub problem: &'a Problem,
    pub cfg: &'a ToolConfig,
    pub tests: TestSet,
    scorer: Option<Program>,
    communicator: Option<Program>,
}

impl<'a> Judge<'a> {
    pub fn new(problem: &'a Problem, cfg: &'a ToolConfig) -> Result<Judge<'a>, String> {
        let tests = gen::ensure_generated(problem, cfg, false)?;
        let (mut scorer, mut communicator) = (None, None);
        if problem.is_interactive() {
            let c = problem.communicator().ok_or("interactive problem without communicator.cpp")?;
            communicator = Some(gen::build(problem, &c, Role::Communicator, cfg)?);
        } else {
            scorer = Some(gen::scorer_program(problem, cfg)?);
        }
        Ok(Judge { problem, cfg, tests, scorer, communicator })
    }

    pub fn grade(&self, sol: &SolutionSpec, full: bool) -> Result<SolutionReport, String> {
        let program = match compile::compile(self.problem, &sol.path, Role::Solution, self.cfg) {
            Ok(c) => c.program,
            Err(CompileError::Failed { .. }) => return Ok(SolutionReport::ce(false)),
            Err(CompileError::Portability(_)) => return Ok(SolutionReport::ce(true)),
            Err(CompileError::Tool(e)) => return Err(e),
        };
        let multiplier = match program.lang {
            Language::Python => self.cfg.python.time_multiplier,
            Language::Rust => self.cfg.rust.time_multiplier,
            Language::Java => self.cfg.java.time_multiplier,
            Language::Cpp | Language::C => 1.0,
        };
        let tl = (self.problem.config.time_limit_ms as f64 * multiplier).round() as u64;
        let ml = self.problem.config.memory_limit_mb;
        let out_dir = self.problem.work_dir()?.join("out").join(sol.rel_name.replace(['/', '.'], "_"));
        // Fresh folder per run: outputs of earlier runs must not pile up.
        let _ = std::fs::remove_dir_all(&out_dir);
        std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

        let mut report = SolutionReport { verdict: Verdict::Ac, portability: false, failed_case: None, max_cpu_ms: 0, max_mem_kb: 0, per_case: Vec::new() };
        for case in &self.tests.cases {
            let (v, r) = if let Some(comm) = &self.communicator {
                interactive::run(&program, comm, &case.input, &out_dir, tl, ml)?
            } else {
                let got = out_dir.join(format!("{}.out", case.name));
                let req = RunRequest {
                    argv: program.argv.clone(),
                    stdin: case.input.clone(),
                    stdout: got.clone(),
                    cwd: out_dir.clone(),
                    time_limit_ms: tl,
                    memory_limit_mb: ml,
                    limit_address_space: program.lang != Language::Java,
                    stop: None,
                };
                let r = runner::run(&req).map_err(|e| format!("running {}: {e}", sol.rel_name))?;
                let v = match runner::classify(&r, &req) {
                    Some(v) => v,
                    None => scoring::score(self.scorer.as_ref(), &case.input, &case.output, &got, &out_dir)?,
                };
                (v, r)
            };
            report.max_cpu_ms = report.max_cpu_ms.max(r.cpu_ms);
            report.max_mem_kb = report.max_mem_kb.max(r.peak_mem_kb);
            report.per_case.push(CaseReport { name: case.name.clone(), verdict: v, cpu_ms: r.cpu_ms, mem_kb: r.peak_mem_kb });
            if v != Verdict::Ac && report.failed_case.is_none() {
                report.verdict = v;
                report.failed_case = Some(case.name.clone());
                if !full {
                    break;
                }
            }
        }
        Ok(report)
    }
}

pub fn fmt_time(ms: u64) -> String {
    format!("{:.2}s", ms as f64 / 1000.0)
}

pub fn fmt_mem(kb: u64) -> String {
    format!("{}MB", kb.div_ceil(1024))
}

fn case_lines(p: &Painter, r: &SolutionReport) -> String {
    let mut t = Table::new(&["  case", "verdict", "time", "mem"]);
    for c in &r.per_case {
        t.row(vec![format!("  {}", c.name), p.verdict(c.verdict.short()), fmt_time(c.cpu_ms), fmt_mem(c.mem_kb)]);
    }
    t.render()
}

/// Run `f` over `items` on `jobs` threads, keeping input order.
fn parallel<T: Sync, R: Send>(items: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = Mutex::new(0usize);
    let results: Mutex<Vec<Option<R>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1).min(items.len().max(1)) {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    let i = *n;
                    *n += 1;
                    i
                };
                if i >= items.len() {
                    break;
                }
                let r = f(&items[i]);
                results.lock().unwrap()[i] = Some(r);
            });
        }
    });
    results.into_inner().unwrap().into_iter().map(|r| r.unwrap()).collect()
}

fn portability_warnings(problem: &Problem, sources: &[PathBuf], cfg: &ToolConfig) -> usize {
    if !cfg.check.warnings {
        return 0;
    }
    let _ = problem;
    sources
        .iter()
        .filter_map(|s| Language::from_path(s).map(|l| check::scan(s, Role::Solution, l)))
        .flatten()
        .filter(|f| f.severity == check::Severity::Warning)
        .count()
}

pub fn grade_alt(problem: &Problem, cfg: &ToolConfig, p: &Painter, full: bool) -> Result<u8, String> {
    let judge = Judge::new(problem, cfg)?;
    let model = problem.model_solution()?;
    let mut sols = vec![SolutionSpec {
        rel_name: compile::display_name(problem, &model),
        path: model,
        expected: Expected::Accepted,
        source: ExpectedSource::Config,
    }];
    for f in problem.alt_solutions() {
        let (expected, source) = verdict::resolve(&f.rel, &problem.config.solutions);
        sols.push(SolutionSpec { rel_name: f.rel, path: f.path, expected, source });
    }
    for s in &sols {
        if s.source == ExpectedSource::None {
            println!("{}", p.warn(&format!(
                "no expected verdict for {} (add it to config.json or put it in solutions/<verdict>/)",
                s.rel_name
            )));
        }
    }
    if cfg.grade.jobs > 1 {
        println!("note: timings measured with {} parallel jobs; use --jobs 1 for precise timing", cfg.grade.jobs);
    }

    let to_run: Vec<&SolutionSpec> = sols.iter().filter(|s| s.expected != Expected::DoNotRun).collect();
    let reports = parallel(&to_run, cfg.grade.jobs, |s| judge.grade(s, full));

    let tl = problem.config.time_limit_ms;
    let mut table = Table::new(&["solution", "expected", "got", "max time", "max mem", "status"]);
    let mut mismatch = false;
    let mut slowest_ac: Option<u64> = None;
    let mut warnings = Vec::new();
    let mut breakdown = String::new();
    let mut results = reports.into_iter();
    for s in &sols {
        if s.expected == Expected::DoNotRun {
            table.row(vec![s.rel_name.clone(), p.verdict("SKIP"), "-".into(), "-".into(), "-".into(), "skipped".into()]);
            continue;
        }
        let r = results.next().unwrap()?;
        let status = if s.expected == Expected::Unknown {
            "?".to_string()
        } else if s.expected.satisfied_by(r.verdict) {
            p.status_ok()
        } else {
            mismatch = true;
            p.status_mismatch()
        };
        if r.verdict == Verdict::Ac {
            slowest_ac = Some(slowest_ac.unwrap_or(0).max(r.max_cpu_ms));
            if r.max_cpu_ms * 2 > tl {
                warnings.push(format!("warning: {} uses {}% of the time limit", s.rel_name, r.max_cpu_ms * 100 / tl));
            }
        }
        if s.expected == Expected::TimeLimitExceeded && r.verdict == Verdict::Tle && r.max_cpu_ms * 10 <= tl * 12 {
            warnings.push(format!("warning: {} is expected TLE but its slowest test is close to the limit", s.rel_name));
        }
        if full {
            breakdown.push_str(&format!("\n{}\n{}", s.rel_name, case_lines(p, &r)));
        }
        table.row(vec![
            s.rel_name.clone(),
            p.verdict(s.expected.short()),
            p.verdict(&r.got()),
            fmt_time(r.max_cpu_ms),
            fmt_mem(r.max_mem_kb),
            status,
        ]);
    }
    print!("{}", table.render());
    match slowest_ac {
        Some(t) => println!(
            "time limit {:.1}s · slowest AC {} ({:.1}x headroom)",
            tl as f64 / 1000.0,
            fmt_time(t),
            tl as f64 / t.max(1) as f64
        ),
        None => println!("time limit {:.1}s · no AC solution", tl as f64 / 1000.0),
    }
    for w in warnings {
        println!("{}", p.warn(&w));
    }
    let n = portability_warnings(problem, &sols.iter().map(|s| s.path.clone()).collect::<Vec<_>>(), cfg);
    if n > 0 {
        println!("{}", p.warn(&format!("portability: {n} warnings (run mietc check)")));
    }
    print!("{breakdown}");
    Ok(if mismatch { 1 } else { 0 })
}

pub fn grade_one(problem: &Problem, cfg: &ToolConfig, p: &Painter, solution: Option<&Path>) -> Result<u8, String> {
    let path = match solution {
        None => problem.model_solution()?,
        Some(s) if s.is_file() => std::path::absolute(s).map_err(|e| e.to_string())?,
        Some(s) => problem.dir.join(s),
    };
    if !path.is_file() {
        return Err(format!("{} not found", path.display()));
    }
    let judge = Judge::new(problem, cfg)?;
    let name = compile::display_name(problem, &path);
    let spec = SolutionSpec { rel_name: name.clone(), path, expected: Expected::Unknown, source: ExpectedSource::None };
    let r = judge.grade(&spec, true)?;
    print!("{}", case_lines(p, &r));
    println!("{name}: {} · max time {} · max mem {}", p.verdict(&r.got()), fmt_time(r.max_cpu_ms), fmt_mem(r.max_mem_kb));
    Ok(if r.verdict == Verdict::Ac { 0 } else { 1 })
}
