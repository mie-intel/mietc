//! A problem folder in mietc's default layout: config.json, spec.cpp, solution, scorer, solutions/.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::lang::Language;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolutionEntry {
    pub filename: String,
    pub verdict: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProblemConfig {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub title: String,
    pub memory_limit_mb: u64,
    pub time_limit_ms: u64,
    #[serde(default)]
    pub sample_cases: u32,
    #[serde(default)]
    pub solutions: Vec<SolutionEntry>,
    #[serde(default)]
    pub executable_name: String,
    pub interactive: Option<bool>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A source file under solutions/.
#[derive(Debug, Clone)]
pub struct SolutionFile {
    /// Path relative to solutions/, with '/' separators (as written in config.json).
    pub rel: String,
    pub path: PathBuf,
    pub lang: Language,
}

#[derive(Debug, Clone)]
pub struct Problem {
    pub dir: PathBuf,
    pub slug: String,
    pub config: ProblemConfig,
}

impl Problem {
    pub fn open(dir: &Path) -> Result<Problem, String> {
        let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
        let config_path = dir.join("config.json");
        if !config_path.is_file() || !dir.join("spec.cpp").is_file() {
            return Err(format!(
                "not a problem folder: {} (missing config.json or spec.cpp)",
                dir.display()
            ));
        }
        let text = fs::read_to_string(&config_path).map_err(|e| format!("{}: {e}", config_path.display()))?;
        let config = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", config_path.display()))?;
        let slug = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        Ok(Problem { dir, slug, config })
    }

    pub fn is_interactive(&self) -> bool {
        self.config.interactive == Some(true)
    }

    fn existing(&self, name: &str) -> Option<PathBuf> {
        Some(self.dir.join(name)).filter(|p| p.is_file())
    }

    pub fn model_solution(&self) -> Result<PathBuf, String> {
        ["solution.cpp", "solution.c", "solution.py"]
            .iter()
            .find_map(|n| self.existing(n))
            .ok_or_else(|| format!("no model solution (solution.cpp/.c/.py) in {}", self.dir.display()))
    }

    pub fn scorer(&self) -> Option<PathBuf> {
        self.existing("scorer.cpp")
    }

    pub fn communicator(&self) -> Option<PathBuf> {
        self.existing("communicator.cpp")
    }

    pub fn alt_solutions(&self) -> Vec<SolutionFile> {
        let mut out = Vec::new();
        collect(&self.dir.join("solutions"), "", &mut out);
        out.sort_by(|a, b| a.rel.cmp(&b.rel));
        out
    }

    /// `<dir>/.mietc`, created with a `.gitignore` that ignores everything in it.
    pub fn work_dir(&self) -> Result<PathBuf, String> {
        let w = self.dir.join(".mietc");
        fs::create_dir_all(&w).map_err(|e| format!("{}: {e}", w.display()))?;
        let gi = w.join(".gitignore");
        if !gi.exists() {
            fs::write(&gi, "*\n").map_err(|e| format!("{}: {e}", gi.display()))?;
        }
        Ok(w)
    }
}

fn collect(dir: &Path, prefix: &str, out: &mut Vec<SolutionFile>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let rel = format!("{prefix}{name}");
        let path = e.path();
        if path.is_dir() {
            collect(&path, &format!("{rel}/"), out);
        } else if let Some(lang) = Language::from_path(&path) {
            out.push(SolutionFile { rel, path, lang });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/aplusb")
    }

    fn copy_fixture() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let dst = tmp.path().join("aplusb");
        copy_dir(&fixture(), &dst);
        (tmp, dst)
    }

    fn copy_dir(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for e in fs::read_dir(src).unwrap() {
            let e = e.unwrap();
            let to = dst.join(e.file_name());
            if e.file_type().unwrap().is_dir() { copy_dir(&e.path(), &to) } else { fs::copy(e.path(), to).unwrap(); }
        }
    }

    #[test]
    fn open_fixture() {
        let p = Problem::open(&fixture()).unwrap();
        assert_eq!(p.slug, "aplusb");
        assert_eq!(p.config.time_limit_ms, 1000);
        assert_eq!(p.config.memory_limit_mb, 256);
        assert_eq!(p.config.solutions[0].filename, "alt_tle.cpp");
        assert!(!p.is_interactive());
        assert_eq!(p.model_solution().unwrap(), p.dir.join("solution.cpp"));
        assert_eq!(p.scorer(), Some(p.dir.join("scorer.cpp")));
        assert_eq!(p.communicator(), None);
    }

    #[test]
    fn not_a_problem_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let err = Problem::open(tmp.path()).unwrap_err();
        assert!(err.contains("not a problem folder") && err.contains("missing config.json or spec.cpp"), "{err}");
    }

    #[test]
    fn alt_solutions_sorted_relative_skips_txt() {
        let p = Problem::open(&fixture()).unwrap();
        let names: Vec<String> = p.alt_solutions().into_iter().map(|s| s.rel).collect();
        assert_eq!(names, [
            "ac/c_ok.c", "ac/fast.cpp", "ac/py_ok.py", "alt_tle.cpp", "rte/abort.cpp",
            "rte/mle.cpp", "tle-quadratic.cpp", "tle/loop.cpp", "wa/off_by_one.cpp",
        ]);
    }

    #[test]
    fn unknown_keys_kept() {
        let (_t, dir) = copy_fixture();
        let text = fs::read_to_string(dir.join("config.json")).unwrap().replacen('{', "{\n  \"foo\": 1,", 1);
        fs::write(dir.join("config.json"), text).unwrap();
        let p = Problem::open(&dir).unwrap();
        assert_eq!(p.config.extra.get("foo"), Some(&serde_json::json!(1)));
        assert_eq!(p.config.extra.get("executable_name"), None, "known keys are typed fields");
    }

    #[test]
    fn work_dir_has_gitignore() {
        let (_t, dir) = copy_fixture();
        let p = Problem::open(&dir).unwrap();
        let w = p.work_dir().unwrap();
        assert_eq!(w, dir.join(".mietc"));
        assert_eq!(fs::read_to_string(w.join(".gitignore")).unwrap(), "*\n");
    }
}
