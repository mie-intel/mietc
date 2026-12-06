//! `mietc.yaml` loading. Merge order (later wins, per key): built-in defaults,
//! nearest `mietc.yaml` above the problem folder, `<problem>/mietc.yaml`, CLI flags.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::platform::{Current, Platform};

pub const FILE_NAME: &str = "mietc.yaml";

#[derive(Debug, Clone)]
pub struct ToolConfig {
    pub cpp: CppCfg,
    pub c: CCfg,
    pub python: PyCfg,
    pub grade: GradeCfg,
    pub check: CheckCfg,
}

#[derive(Debug, Clone)]
pub struct CppCfg {
    pub compiler: String,
    pub solution: Flags,
    pub scorer: Flags,
    pub spec: Flags,
}

#[derive(Debug, Clone)]
pub struct CCfg {
    pub compiler: String,
    pub solution: Flags,
}

#[derive(Debug, Clone)]
pub struct PyCfg {
    pub command: String,
    pub time_multiplier: f64,
}

#[derive(Debug, Clone)]
pub struct GradeCfg {
    pub jobs: usize,
}

#[derive(Debug, Clone)]
pub struct CheckCfg {
    pub warnings: bool,
}

#[derive(Debug, Clone)]
pub struct Flags {
    pub flags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct CliOverrides {
    pub jobs: Option<usize>,
}

#[derive(Debug)]
pub struct LoadedConfig {
    pub config: ToolConfig,
    /// Files merged, in merge order.
    pub sources: Vec<PathBuf>,
}

fn flags(v: &[&str]) -> Flags {
    Flags { flags: v.iter().map(|s| s.to_string()).collect() }
}

impl Default for ToolConfig {
    fn default() -> Self {
        ToolConfig {
            cpp: CppCfg {
                compiler: Current::default_cpp_compiler(),
                solution: flags(&["-std=gnu++20", "-O2", "-Wall", "-pipe"]),
                scorer: flags(&["-std=c++23", "-O1", "-Wall", "-pedantic"]),
                spec: flags(&["-std=c++20", "-O2"]),
            },
            c: CCfg { compiler: Current::default_c_compiler(), solution: flags(&["-std=gnu11", "-O2", "-Wall", "-pipe", "-lm"]) },
            python: PyCfg {
                command: Current::DEFAULT_PYTHON.into(),
                time_multiplier: 1.0,
            },
            // More parallel runs than this distort timings enough to flip verdicts
            // (measured on a real problem: 8+ jobs turned ACs into TLEs).
            grade: GradeCfg { jobs: (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) / 2).clamp(1, 4) },
            check: CheckCfg { warnings: true },
        }
    }
}

// Partial mirrors of the config: every field optional so a file sets only what it names.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PartialFile {
    cpp: Option<PartialCpp>,
    c: Option<PartialC>,
    python: Option<PartialPy>,
    grade: Option<PartialGrade>,
    check: Option<PartialCheck>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialCpp {
    compiler: Option<String>,
    solution: Option<PartialFlags>,
    scorer: Option<PartialFlags>,
    spec: Option<PartialFlags>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialC {
    compiler: Option<String>,
    solution: Option<PartialFlags>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialPy {
    command: Option<String>,
    time_multiplier: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialGrade {
    jobs: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialCheck {
    warnings: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartialFlags {
    flags: Option<Vec<String>>,
}

fn set<T>(dst: &mut T, src: Option<T>) {
    if let Some(v) = src {
        *dst = v;
    }
}

fn set_flags(dst: &mut Flags, src: Option<PartialFlags>) {
    if let Some(f) = src {
        set(&mut dst.flags, f.flags);
    }
}

impl ToolConfig {
    fn apply(&mut self, p: PartialFile) {
        if let Some(cpp) = p.cpp {
            set(&mut self.cpp.compiler, cpp.compiler);
            set_flags(&mut self.cpp.solution, cpp.solution);
            set_flags(&mut self.cpp.scorer, cpp.scorer);
            set_flags(&mut self.cpp.spec, cpp.spec);
        }
        if let Some(c) = p.c {
            set(&mut self.c.compiler, c.compiler);
            set_flags(&mut self.c.solution, c.solution);
        }
        if let Some(py) = p.python {
            set(&mut self.python.command, py.command);
            set(&mut self.python.time_multiplier, py.time_multiplier);
        }
        if let Some(g) = p.grade {
            set(&mut self.grade.jobs, g.jobs);
        }
        if let Some(ch) = p.check {
            set(&mut self.check.warnings, ch.warnings);
        }
    }
}

fn read(path: &Path) -> Result<PartialFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(PartialFile::default());
    }
    serde_yaml_ng::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load(problem_dir: &Path, cli: &CliOverrides) -> Result<LoadedConfig, String> {
    let problem_dir = std::path::absolute(problem_dir).map_err(|e| e.to_string())?;
    let mut sources = Vec::new();
    if let Some(repo) = problem_dir.ancestors().skip(1).map(|d| d.join(FILE_NAME)).find(|f| f.is_file()) {
        sources.push(repo);
    }
    let own = problem_dir.join(FILE_NAME);
    if own.is_file() {
        sources.push(own);
    }
    let mut config = ToolConfig::default();
    for s in &sources {
        config.apply(read(s)?);
    }
    set(&mut config.grade.jobs, cli.jobs);
    Ok(LoadedConfig { config, sources })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn none() -> CliOverrides {
        CliOverrides::default()
    }

    #[test]
    fn defaults_when_no_file() {
        let tmp = tempfile::tempdir().unwrap();
        let prob = tmp.path().join("prob");
        fs::create_dir(&prob).unwrap();
        let c = load(&prob, &none()).unwrap();
        assert_eq!(c.config.cpp.solution.flags, ["-std=gnu++20", "-O2", "-Wall", "-pipe"]);
        assert_eq!(c.config.cpp.scorer.flags, ["-std=c++23", "-O1", "-Wall", "-pedantic"]);
        assert_eq!(c.config.cpp.spec.flags, ["-std=c++20", "-O2"]);
        assert_eq!(c.config.c.solution.flags, ["-std=gnu11", "-O2", "-Wall", "-pipe", "-lm"]);
        assert_eq!(c.config.python.time_multiplier, 1.0);
        assert!((1..=4).contains(&c.config.grade.jobs), "{}", c.config.grade.jobs);
        assert!(c.config.check.warnings);
        assert!(c.sources.is_empty());
    }

    #[test]
    fn repo_file_found_walking_up() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("mietc.yaml"), "cpp:\n  compiler: clang++\n").unwrap();
        let prob = tmp.path().join("a/b/prob");
        fs::create_dir_all(&prob).unwrap();
        let c = load(&prob, &none()).unwrap();
        assert_eq!(c.config.cpp.compiler, "clang++");
        assert_eq!(c.sources, [tmp.path().join("mietc.yaml")]);
    }

    #[test]
    fn problem_file_overrides_repo_per_key() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("mietc.yaml"), "cpp:\n  compiler: clang++\n").unwrap();
        let prob = tmp.path().join("prob");
        fs::create_dir(&prob).unwrap();
        fs::write(prob.join("mietc.yaml"), "cpp:\n  solution:\n    flags: [-O3]\n").unwrap();
        let c = load(&prob, &none()).unwrap();
        assert_eq!(c.config.cpp.compiler, "clang++");
        assert_eq!(c.config.cpp.solution.flags, ["-O3"]);
        assert_eq!(c.config.cpp.scorer.flags, ["-std=c++23", "-O1", "-Wall", "-pedantic"]);
        assert_eq!(c.sources, [tmp.path().join("mietc.yaml"), prob.join("mietc.yaml")]);
    }

    #[test]
    fn cli_jobs_overrides_files() {
        let tmp = tempfile::tempdir().unwrap();
        let prob = tmp.path().join("prob");
        fs::create_dir(&prob).unwrap();
        fs::write(prob.join("mietc.yaml"), "grade:\n  jobs: 2\n").unwrap();
        let c = load(&prob, &CliOverrides { jobs: Some(1) }).unwrap();
        assert_eq!(c.config.grade.jobs, 1);
    }

    #[test]
    fn invalid_yaml_reports_path() {
        let tmp = tempfile::tempdir().unwrap();
        let prob = tmp.path().join("prob");
        fs::create_dir(&prob).unwrap();
        fs::write(prob.join("mietc.yaml"), "cpp: [oops\n").unwrap();
        let err = load(&prob, &none()).unwrap_err();
        assert!(err.contains(&prob.join("mietc.yaml").display().to_string()), "{err}");
    }
}
